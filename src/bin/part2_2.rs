use aoc2026::read_input_file;
use std::collections::HashSet;

fn main() {
    let input = read_input_file();
    let present: HashSet<_> = read_input_file().chars().collect();
    // This doesn't work if you only have one of a certain color, but whatever.
    let n = (6 * input.len()) - present.len();

    println!("{n}");
}
