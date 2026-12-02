use itertools::Itertools;
use std::fs::read_to_string;

fn main() {
    let input = read_to_string("input/part1.txt").unwrap();

    let result = input
        .lines()
        .map(|line| line.parse::<i32>().unwrap())
        .counts()
        .into_iter()
        .sorted_unstable_by(|(_, a), (_, b)| a.cmp(&b))
        .take(3)
        .map(|(k, _)| k)
        .fold(1, |n, s| s * n);
    println!("{result}");
}
