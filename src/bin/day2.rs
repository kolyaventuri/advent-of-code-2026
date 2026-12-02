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
// const INST_BYTES: &[u8] = INSTRUCTIONS.as_bytes();

fn part1(input: &str) -> Result<i64, Box<dyn Error>> {
    let mut result = 0;

    let mut current: i8 = 0;
    for char in input.chars() {
        if char == '\n' { break; }

        let i = INSTRUCTIONS.find(char).ok_or("Invalid instruction")? as i8;
        let mut step = i - current;
        if step == 0 {
            step = 6;
        } else if step < 0 {
            step += 6;
        }

        // let last = current;
        current += step;
        result += step as i64;

        if current > 5 {
            current -= 6;
        }

        // println!("At {current}[{}] move {} to [{}]", INST_BYTES[last as usize] as char, step, INST_BYTES[current as usize] as char);
    }

    return Ok(result);
}

fn solve(input: &str) -> Result<(i64, i64), Box<dyn Error>> {
    let part2 = 0;
    let part1_result = part1(input)?;

    return Ok((part1_result, part2));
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
