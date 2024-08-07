use crossterm::{cursor, execute, terminal, ExecutableCommand, QueueableCommand};
use std::io::{self, stdout, Stdout, Write};
use std::sync::mpsc::channel;
use std::{thread, time};

#[derive(PartialEq, PartialOrd, Clone, Copy)]
struct Point {
    x: u32,
    y: u32,
}

fn main() {
    let mut stdout = stdout();
    let mut position = starting_position_factory();
    let (tx, rx) = channel();
    ctrlc::set_handler(move || tx.send(()).unwrap()).unwrap();

    stdout.execute(terminal::EnterAlternateScreen).unwrap();
    set_terminal_settings(&mut stdout).unwrap();

    loop {
        let frame = draw_frame(&position);
        stdout.write_all(frame.as_bytes()).unwrap();
        stdout.flush().unwrap();

        update_frame(&mut position);
        thread::sleep(time::Duration::from_millis(100));
        stdout
            .queue(terminal::Clear(terminal::ClearType::FromCursorDown))
            .unwrap();

        match rx.try_recv() {
            Ok(_) => break,
            Err(_) => continue,
        }
    }
    stdout.execute(cursor::Show).unwrap();
    stdout.execute(terminal::LeaveAlternateScreen).unwrap();
}

fn set_terminal_settings(stdout: &mut Stdout) -> io::Result<()> {
    execute!(
        stdout,
        cursor::Hide,
        terminal::Clear(terminal::ClearType::FromCursorDown),
        terminal::SetSize(50, 50),
        terminal::ScrollUp(50),
    )?;

    Ok(())
}

fn starting_position_factory() -> Vec<Point> {
    return vec![
        Point { x: 48, y: 24 },
        Point { x: 48, y: 25 },
        Point { x: 48, y: 26 },
        Point { x: 47, y: 25 },
        Point { x: 49, y: 26 },
    ];
}

fn count_live_neighbours(live_points: &Vec<Point>, point: &Point) -> u32 {
    let mut count = 0;

    for live_point in live_points {
        let x_diff = live_point.x.abs_diff(point.x);
        let y_diff = live_point.y.abs_diff(point.y);

        if (x_diff <= 1 && y_diff <= 1) && !(y_diff == 0 && x_diff == 0) {
            count += 1;
        };
    }
    count
}

fn update_frame(live_points: &mut Vec<Point>) -> String {
    let copy = live_points.clone();
    for y in 0..50 {
        for x in 0..100 {
            let point = match live_points.iter().find(|p| p.x == x && p.y == y) {
                None => Point { x, y },
                Some(value) => *value,
            };

            let count = count_live_neighbours(&copy, &point);

            if count < 2 || count > 3 {
                match live_points.iter().position(|x| *x == point) {
                    Some(index) => live_points.remove(index),
                    None => continue,
                };
            }

            if count == 3 {
                match live_points
                    .iter()
                    .find(|p| p.x == point.x && p.y == point.y)
                {
                    None => {
                        live_points.push(point);
                    }
                    Some(_) => continue,
                }
            }
        }
    }

    String::new()
}

fn draw_frame(live_points: &Vec<Point>) -> String {
    let mut content = String::new();
    for y in 0..50 {
        for x in 0..100 {
            let mut flag: bool = false;
            for point in live_points {
                if point.x == x && point.y == y {
                    content.push_str("*");
                    flag = true;
                    break;
                }
            }
            if !flag {
                content.push_str(".");
            }
        }
        content.push_str("\n");
    }

    content
}
