use std::{error::Error, process::ExitCode, collections::HashMap};
use aoc26::read_input;

fn run() -> Result<(), Box<dyn Error>> {
    let input = read_input(3);

    let (part1, part2) = solve(&input)?;
    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
    Ok(())
}

fn solve(input: &str) -> Result<(i64, i64), Box<dyn Error>> {
    let mut part1 = 0;
    let part2 = 0;

    let _checked: HashMap<&str, bool> = HashMap::new();

    let grid: Vec<Vec<char>> = input
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    for (row, line) in grid.iter().enumerate() {
        let chars = line.iter();

        for (col, &ch) in chars.enumerate() {
            if ch != '#' { continue; }
            let remain = grid[row].len() - col;

            for i in 1..remain {
                // Matched top right corner
                if grid[row][i + col] == '#' {
                    // Can't exist -- Bottom edge would exist beyond bounds
                    if (row + i) > grid.len() - 1 { continue; }

                    // Check bottom left
                    if grid[row + i][col] != '#' { continue; }
                    // Check bottom right
                    if grid[row + i][col + i] != '#' { continue; }

                    part1 += 1;
                }
            }
        }
    }

    return Ok((part1, part2));

}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("day3: {error}");
            ExitCode::FAILURE
        }
    }
}
