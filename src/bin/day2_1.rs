use aoc2026::read_input_file;

fn main() {
    let input = read_input_file();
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
