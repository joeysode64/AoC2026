use aoc2026::read_input_file;
use std::collections::HashSet;

fn get_ascii_num(n: u8) -> u64 {
    if !(b'0'..=b'9').contains(&n) {
        panic!();
    }

    (n - b'0') as u64
}

fn apply_op(n: u64, op: &[u8]) -> u64 {
    match op[1] {
        b'0'..=b'9' => {
            if op[2] != b'-' {
                (n * 10) + get_ascii_num(op[1])
            } else {
                n.to_string()
                    .replace(op[1] as char, &(op[4] as char).to_string())
                    .parse()
                    .unwrap()
            }
        }
        b'*' => n * get_ascii_num(op[2]),
        b'/' => n / get_ascii_num(op[2]),
        b'o' => format!("{:o}", n).parse().unwrap(),
        b'b' => n / 10,
        _ => panic!(),
    }
}

fn main() {
    let input = read_input_file();
    let ops: Vec<_> = input.split_whitespace().collect();

    let mut seen: HashSet<u64> = HashSet::from([0]);
    let mut prev = vec![0u64];
    while !prev.is_empty() {
        let mut new = Vec::new();
        for &num in &prev {
            for &op in &ops {
                let n = apply_op(num, op.as_bytes());
                if n <= 9999 && seen.insert(n) {
                    new.push(n);
                }
            }
        }
        prev = new;
    }

    let result: u64 = seen.into_iter().sum();
    println!("{result}");
}
