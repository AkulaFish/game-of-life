use crossterm::{cursor, execute, terminal, QueueableCommand};
use std::io::{stdout, Stdout, Write};
use std::sync::mpsc::channel;
use std::{thread, time};

const FRAME_RATE: u64 = 100;

#[derive(Clone)]
struct Frame {
    points: Vec<Point>,
    frame: String,
}

impl Frame {
    fn new() -> Self {
        let mut points = Vec::new();
        let mut frame = String::new();

        for y in 0..50 {
            for x in 0..100 {
                if x == 48 && y == 24 {
                    points.push(Point::new(48, 24));
                } else if x == 48 && y == 25 {
                    points.push(Point::new(48, 25));
                } else if x == 48 && y == 26 {
                    points.push(Point::new(48, 26));
                } else if x == 47 && y == 25 {
                    points.push(Point::new(47, 25));
                } else if x == 49 && y == 26 {
                    points.push(Point::new(49, 26));
                } else {
                    points.push(Point { x, y, alive: false });
                    frame.push_str(" ");
                    continue;
                }
                frame.push_str("◼");
            }
            frame.push_str("\n");
        }
        Self { points, frame }
    }

    fn count_neighbours(&self, point: &Point) -> u32 {
        let mut count = 0;
        for current_point in &self.points {
            if !current_point.alive {
                continue;
            }

            let x_diff = current_point.x.abs_diff(point.x);
            let y_diff = current_point.y.abs_diff(point.y);

            if (x_diff <= 1 && y_diff <= 1) && !(y_diff == 0 && x_diff == 0) {
                count += 1;
            };
        }
        count
    }

    fn update(&mut self) {
        let mut points_buffer: Vec<Point> = Vec::new();
        self.frame = String::new();

        for point in &self.points {
            let count_neighbours = self.count_neighbours(&point);
            let mut current_point = point.clone();

            if count_neighbours < 2 || count_neighbours > 3 {
                current_point.alive = false;
            } else if count_neighbours == 3 {
                current_point.alive = true;
            }

            if current_point.alive {
                self.frame.push_str("◼");
            } else {
                self.frame.push_str(" ");
            }

            if current_point.x % 100 == 0 {
                self.frame.push_str("\n");
            }
            points_buffer.push(current_point);
        }
        self.points = points_buffer
    }
}

#[derive(Clone)]
struct Point {
    x: u32,
    y: u32,
    alive: bool,
}

impl Point {
    fn new(x: u32, y: u32) -> Self {
        return Self { x, y, alive: true };
    }
}

fn main() {
    let mut stdout = stdout();
    let (tx, rx) = channel();
    ctrlc::set_handler(move || tx.send(()).unwrap()).unwrap();
    let mut game = Frame::new();
    set_terminal_settings(&mut stdout);
    loop {
        stdout.write_all(game.frame.as_bytes()).unwrap();
        stdout.flush().unwrap();
        game.update();

        thread::sleep(time::Duration::from_millis(1000 / FRAME_RATE));
        stdout
            .queue(terminal::Clear(terminal::ClearType::FromCursorDown))
            .unwrap();

        match rx.try_recv() {
            Ok(_) => {
                leave_game(&mut stdout);
                break;
            }
            Err(_) => continue,
        }
    }
}

fn set_terminal_settings(stdout: &mut Stdout) {
    execute!(
        stdout,
        terminal::EnterAlternateScreen,
        cursor::Hide,
        terminal::Clear(terminal::ClearType::FromCursorDown),
        terminal::SetSize(50, 100),
        terminal::ScrollUp(4),
    )
    .unwrap();
}

fn leave_game(stdout: &mut Stdout) {
    execute!(stdout, cursor::Show, terminal::LeaveAlternateScreen).unwrap()
}
