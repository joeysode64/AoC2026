use std::{collections::HashSet, fs::read_to_string, iter::repeat_n};

use itertools::Itertools;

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
    let input = read_to_string("input/part5.txt").unwrap();

    let ops: Vec<_> = input.split_whitespace().collect();
    let result = (1..=3)
        .flat_map(|k| repeat_n(ops.iter().copied(), k).multi_cartesian_product())
        .map(|v| v.into_iter().fold(0u64, |n, op| apply_op(n, op.as_bytes())))
        .chain(Some(0))
        .collect::<HashSet<_>>()
        .into_iter()
        .sum::<u64>();
    println!("{result}");
}
