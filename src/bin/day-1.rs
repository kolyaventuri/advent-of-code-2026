/**
 * Re-implementation of 2025's Day 2 as practice
 */
use std::{error::Error, process::ExitCode};
use aoc26::read_input;

fn run() -> Result<(), Box<dyn Error>> {
    let input = read_input(-1);

    let (part1, part2) = solve(&input)?;
    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
    Ok(())
}

fn is_palindromic(num: i64) -> (bool, bool) {
    let str = num.to_string();

    let mut part = String::new();
    let mut part1 = false;
    let mut part2 = false;

    for (i, c) in str.chars().enumerate() {
        if i == str.len() / 2 { return (part1, part2); }

        part.push(c);
        let collapses = str.replace(&part, "").len() == 0;
        if str.len() % 2 == 0 && part.len() == str.len() / 2 && collapses {
            part1 = true;
        }

        if collapses {
            part2 = true;
        }
    }

    return (part1, part2);
}

fn find_invalid(start: i64, end: i64) -> Vec<(i64, i64)> {
    let mut numbers: Vec<(i64, i64)> = Vec::new();

    for i in start..=end {
        let mut part1 = 0;
        let mut part2 = 0;

        let (a, b) = is_palindromic(i);
        if a { part1 += i; }
        if b { part2 += i; }

        numbers.push((part1, part2));
    }

    return numbers;
}

fn solve(input: &str) -> Result<(i64, i64), Box<dyn Error>> {
    let mut part1 = 0;
    let mut part2 = 0;

    for chunk in input.split(',') {
        let (a, b) = chunk.split_once('-').ok_or("Invalid chunk")?;
        let a = a.chars()
            .filter(|c| c.is_ascii_digit())
            .collect::<String>()
            .parse::<i64>()?;
        let b = b.chars()
            .filter(|c| c.is_ascii_digit())
            .collect::<String>()
            .parse::<i64>()?;

        for n in find_invalid(a, b) {
            part1 += n.0;
            part2 += n.1;
        }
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
