use std::fs::read_to_string;

fn main() {
    let input = read_to_string("input/part2.txt").unwrap();

    let colors = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut n = 0;
    for c in input.chars().skip(1) {
        n += 1;

        while colors[n % colors.len()] != c {
            n += 1;
        }
    }

    println!("{n}");
}
