use std::{env, fs};

fn get_input() -> Result<(String, usize), String> {
    let path = env::args().nth(1).ok_or_else(|| "No input file given")?;
    let input =
        fs::read_to_string(&path).map_err(|e| format!("Failed to open `{path}`: \"{e}\""))?;
    let mut lines = input.lines().rev();
    let size = lines
        .next()
        .and_then(|line| line.split_whitespace().last())
        .and_then(|s| s.parse::<usize>().ok())
        .ok_or_else(|| "Invalid input")?;
    let start = lines
        .next()
        .and_then(|line| line.split_whitespace().last())
        .and_then(|s| s.parse::<usize>().ok())
        .ok_or_else(|| "Invalid input")?;
    let mut text = String::with_capacity((start + size).saturating_sub(1));
    text.push_str(
        lines
            .next()
            .and_then(|line| line.split_whitespace().last())
            .ok_or_else(|| "Invalid input")?,
    );

    Ok((text, size))
}

fn main() -> Result<(), String> {
    let (mut text, size) = get_input()?;

    let mut n = 0;
    while text.len() < text.capacity() {
        let span = text[n..=(n + n)].to_string();
        span.chars()
            .rev()
            .take(text.capacity() - text.len())
            .for_each(|c| text.push(c));
        n += 1;
    }

    let password = &text[(text.len() - size)..];
    println!("{password}");

    Ok(())
}
