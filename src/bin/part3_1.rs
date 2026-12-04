use std::fs::read_to_string;

fn main() {
    let input = read_to_string("input/part3.txt").unwrap();
    let grid: Vec<_> = input
        .lines()
        .map(|line| line.chars().map(|c| c == '#').collect::<Vec<_>>())
        .collect();
    let rows = grid.len();
    let cols = grid[0].len();
    let mut num_squares = 0;
    for y in 0..(rows - 1) {
        for x in 0..(cols - 1) {
            if grid[y][x] {
                let n = (rows - y).min(cols - x);
                for i in 1..n {
                    if grid[y][x + i] && grid[y + i][x] && grid[y + i][x + i] {
                        num_squares += 1;
                    }
                }
            }
        }
    }

    println!("{num_squares}");
}
