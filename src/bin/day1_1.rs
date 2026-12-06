use aoc2026::read_input_file;
use itertools::Itertools;

fn main() {
    let input = read_input_file();
    let result = input
        .lines()
        .map(|line| line.parse::<i32>().unwrap())
        .counts()
        .into_iter()
        .sorted_unstable_by(|(_, a), (_, b)| b.cmp(&a))
        .take(3)
        .map(|(k, _)| k)
        .fold(1, |n, s| s * n);
    println!("{result}");
}
