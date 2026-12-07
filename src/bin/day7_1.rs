use aoc2026::read_input_file;
use regex::Regex;
use std::collections::HashMap;

fn main() {
    let is_at_regex = Regex::new(r"^.* is at (\d+),(\d+)").unwrap();
    let is_from_regex = Regex::new(r"is ([+-]\d+),([+-]\d+) from (\S+)").unwrap();
    let is_between_regex = Regex::new(r"is between (\S+) and (\S+)").unwrap();

    let input = read_input_file();
    let lines: Vec<_> = input.lines().collect();
    let mut map: HashMap<String, (i32, i32)> = HashMap::new();
    while !map.contains_key("SHOVEL") {
        for &line in &lines {
            let name = line.split_whitespace().nth(0).unwrap().to_string();
            if map.contains_key(&name) {
                continue;
            } else if let Some(caps) = is_at_regex.captures(line) {
                let x = caps[1].parse().unwrap();
                let y = caps[2].parse().unwrap();
                map.insert(name, (x, y));
            } else if let Some(caps) = is_from_regex.captures(line) {
                let Some((x, y)) = map.get(&caps[3].to_string()) else {
                    continue;
                };
                let dx: i32 = caps[1].parse().unwrap();
                let dy: i32 = caps[2].parse().unwrap();
                map.insert(name, (x + dx, y + dy));
            } else if let Some(caps) = is_between_regex.captures(line) {
                let Some((ax, ay)) = map.get(&caps[1].to_string()) else {
                    continue;
                };
                let Some((bx, by)) = map.get(&caps[2].to_string()) else {
                    continue;
                };
                let x = (ax + bx) / 2;
                let y = (ay + by) / 2;
                map.insert(name, (x, y));
            } else {
                panic!("Invalid line: \"{}\"", line);
            }
        }
    }

    let (x, y) = map["SHOVEL"];
    println!("{x},{y}");
}
