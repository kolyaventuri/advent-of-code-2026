use std::{error::Error, process::ExitCode};
use aoc26::read_input;

fn run() -> Result<(), Box<dyn Error>> {
    let input = read_input(4);

    let (part1, part2) = solve(&input)?;
    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
    Ok(())
}

fn chunk(line: &str, len: usize) -> Vec<&str> {
    let chunks: Vec<&str> = line
        .as_bytes()
        .chunks(3)
        .map(|chunk| std::str::from_utf8(chunk).unwrap())
        .collect();

    return chunks;
}

fn get_minimum(line: &str) -> u8 {
    
    return 0;
}

fn solve(input: &str) -> Result<(i64, i64), Box<dyn Error>> {
    let mut part1 = 1;
    let part2 = 1;

    for line in input.lines() {
        println!("min: {}", get_minimum(line));
    }

    return Ok((part1, part2));

}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("day4: {error}");
            ExitCode::FAILURE
        }
    }
}
