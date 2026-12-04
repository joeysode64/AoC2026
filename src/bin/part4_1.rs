use std::fs::read_to_string;

fn get_min_length(s: &[u8]) -> usize {
    'counter: for n in 1..s.len() {
        let mut pattern = s[..n].to_vec();

        for chunk in s.chunks(n).skip(1) {
            for (i, &c) in chunk.iter().enumerate() {
                if c == b'?' {
                    continue;
                }

                if pattern[i] == b'?' {
                    pattern[i] = c;
                } else if pattern[i] != c {
                    continue 'counter;
                }
            }
        }

        return n;
    }

    s.len()
}

fn main() {
    let input = read_to_string("input/part4.txt").unwrap();

    let result: usize = input
        .lines()
        .map(|line| get_min_length(line.as_bytes()))
        .sum();
    println!("{result}")
}
