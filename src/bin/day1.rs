use std::{error::Error, process::ExitCode, collections::HashMap};
use aoc26::read_input;

fn run() -> Result<(), Box<dyn Error>> {
    let input = read_input(1);

    let (part1, part2) = solve(&input)?;
    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
    Ok(())
}

fn solve(input: &str) -> Result<(i64, i64), Box<dyn Error>> {
    let mut part1 = 1;
    let mut part2 = 1;

    let mut counts = HashMap::new();

    for line in input.lines() {
        let val = line.parse::<i64>()?;

        *counts.entry(val).or_insert(0) += 1;
    }

    let mut entries: Vec<_> = counts.iter().collect();
    entries.sort_by(|a, b| a.1.cmp(b.1));

    let size = counts.len();
    for i in 0..3 {
        let (high, _) = entries[size - i - 1];
        let (low, _) = entries[i];
        part1 *= high;
        part2 *= low;
    }

    return Ok((part1, part2));

}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("day1: {error}");
            ExitCode::FAILURE
        }
    }
}
