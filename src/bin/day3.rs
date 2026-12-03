use std::{error::Error, process::ExitCode};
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
    let mut part2 = 0;

    let mut points: Vec<(i16, i16)> = Vec::new();

    let grid: Vec<Vec<char>> = input
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    for (row, line) in grid.iter().enumerate() {
        let chars = line.iter();

        for (col, &ch) in chars.enumerate() {
            if ch != '#' { continue; }
            points.push((row as i16, col as i16));
            let remain = grid[row].len() - col;

            // Standard rotation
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

    for (y1, x1) in points.iter() {
        for (y2, x2) in points.iter() {
            if y1 == y2 && x1 == x2 { continue; }

            let dy = y2 - y1;
            let dx = x2 - x1;

            let bl_y = y1 + dx;
            let bl_x = x1 - dy;
            if bl_y < 0 || bl_x < 0 { continue; }
            if (bl_y as usize) > grid.len() - 1 { continue; }
            if bl_x as usize > grid[bl_y as usize].len() - 1 { continue; }

            let br_y = y2 + dx;
            let br_x = x2 - dy;
            if br_y < 0 || br_x < 0 { continue; }
            if br_y as usize > grid.len() -1 { continue; }
            if br_x as usize > grid[bl_y as usize].len() - 1 { continue; }

            let bl = grid[bl_y as usize][bl_x as usize];
            let br = grid[br_y as usize][br_x as usize];

            if bl == '#' && br == '#' { part2 += 1; }
        }
    }

    part2 /= 4;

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
