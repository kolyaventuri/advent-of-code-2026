use std::{error::Error, process::ExitCode};
use aoc26::read_input;

fn run() -> Result<(), Box<dyn Error>> {
    let input = read_input(2);

    let (part1, part2) = solve(&input)?;
    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
    Ok(())
}

const INSTRUCTIONS: &str = "roygbv";

fn part1(input: &str) -> Result<(i64, [i16; 6]), Box<dyn Error>> {
    let mut result = 0;
    let mut counts: [i16; 6] = [0; 6];

    let mut current: i8 = 0;
    for char in input.chars() {
        if char == '\n' { break; }

        let i = INSTRUCTIONS.find(char).ok_or("Invalid instruction")? as i8;
        counts[i as usize] += 1;

        let mut step = i - current;
        if step < 1 {
            step += 6;
        }

        // let last = current;
        current += step;
        result += step as i64;

        if current > 5 {
            current -= 6;
        }
    }

    return Ok((result, counts));
}

fn part2(mut counts: [i16; 6], size: usize) -> Result<i64, Box<dyn Error>> {
    let mut result = 0;

    let mut current: i8 = 0;
    for _ in 0..size {
        let mut cursor = current;
        let mut map_val = counts[cursor as usize];
        let mut checks = 0;

        // Currently checked instruction has no entries remaining
        // loop through the options until we find the next largest step
        while map_val < 1 {
            // Don't loop back around
            checks += 1;
            if checks > 5 { break; }

            cursor -= 1;
            if cursor < 0 { cursor += 6; }
            map_val = counts[cursor as usize];
        }

        let mut step = cursor - current;
        if step < 1 { step += 6; }

        current = cursor;

        counts[cursor as usize] -= 1;
        result += step as i64;
    }

    return Ok(result);
}

fn solve(input: &str) -> Result<(i64, i64), Box<dyn Error>> {
    let (part1_result, read_map) = part1(input)?;
    let part2_result = part2(read_map, input.len() - 1)?;

    return Ok((part1_result, part2_result));
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("day2: {error}");
            ExitCode::FAILURE
        }
    }
}
