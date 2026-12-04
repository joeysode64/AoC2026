use std::{collections::HashSet, fs::read_to_string};

fn main() {
    let input = read_to_string("input/part3.txt").unwrap();

    let mut pins = HashSet::new();
    for (y, line) in input.lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c == '#' {
                pins.insert((x as i32, y as i32));
            }
        }
    }

    let mut num_squares = 0;
    for &a in &pins {
        for &b in &pins {
            if a == b {
                continue;
            }

            let (x, y) = a;
            let dx = b.0 - x;
            let dy = b.1 - y;

            if !pins.contains(&(x - dy, y + dx)) {
                continue;
            }

            if !pins.contains(&(x + dx - dy, y + dx + dy)) {
                continue;
            }

            num_squares += 1;
        }
    }
    num_squares /= 4;

    println!("{num_squares}");
}
