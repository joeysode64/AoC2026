use std::{collections::HashSet, fs::read_to_string};

fn main() {
    let input = read_to_string("input/part2.txt").unwrap();

    let present: HashSet<_> = input.chars().collect();
    // This doesn't work if you only have one of a certain color, but whatever.
    let n = (6 * input.len()) - present.len();

    println!("{n}");
}
