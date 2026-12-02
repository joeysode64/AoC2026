use std::{collections::HashSet, fs::read_to_string};

fn main() {
    let input = read_to_string("input/part2.txt").unwrap();

    let present: HashSet<_> = input.chars().collect();
    let n = (6 * input.len()) - present.len();

    println!("{n}");
}
