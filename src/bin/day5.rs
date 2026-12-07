use std::{error::Error, process::ExitCode, collections::LinkedList, collections::HashSet};
use aoc26::read_input;

fn run() -> Result<(), Box<dyn Error>> {
    let input = read_input(5);

    let (part1, part2) = solve(&input)?;
    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
    Ok(())
}

fn oct(num: u32) -> u32 {
    let octal_digits = format!("{num:o}");
    return octal_digits.parse::<u32>().unwrap();
}

fn list_to_dec(list: &mut LinkedList<u8>) -> u32 {
    let mut result: u32 = 0;

    let mut exp: u32 = 0;
    for i in list {
        result += (10 as u32).pow(exp) * *i as u32;
        exp += 1;
    }

    return result;
}

fn replace_with(list: &mut LinkedList<u8>, val: u32) {
    let mut v = val;

    list.clear();
    while v > 0 {
        let part = v % 10;
        v /= 10;
        list.push_back(part as u8);
    }
}

fn replace_in(list: &mut LinkedList<u8>, from: u8, to: u8) {
    for i in list {
        if *i == from {
            *i = to;
        }
    }
}

fn mult_f(list: &mut LinkedList<u8>, by: f32) {
    let val = list_to_dec(list);
    let new_val = (val as f32) * by;

    replace_with(list, new_val as u32);
}

fn mult(list: &mut LinkedList<u8>, by: u8) {
    mult_f(list, by as f32);
}

fn div(list: &mut LinkedList<u8>, by: u8) {
    let d: f32 = 1.0 / (by as f32);

    mult_f(list, d);
}

fn bksp(list: &mut LinkedList<u8>) {
    list.pop_front();
    if list.iter().count() == 0 {
        list.push_back(0);
    }
}

fn build(buttons: &[String], max_depth: usize, current: &mut Vec<String>, result: &mut Vec<Vec<String>>) {
    result.push(current.clone());

    if current.len() >= max_depth {
        return;
    }

    for button in buttons {
        current.push(button.clone());
        build(buttons, max_depth, current, result);
        current.pop();
    }
}

const MAX_ALLOWED: u32 = 9999;

fn build_part2(buttons: &[String], current: &mut Vec<String>, result: &mut Vec<Vec<String>>, set: &mut HashSet<u32>) {
    result.push(current.clone());

    let Ok(val) = check(current) else {
        return;
    };

    if val > MAX_ALLOWED {
        return;
    }
    set.insert(val);

    for button in buttons {
        current.push(button.clone());
        build_part2(buttons, current, result, set);
        current.pop();
    }
}

fn check(sequence: &[String]) -> Result<u32, Box<dyn Error>> {
    let mut display: LinkedList<u8> = LinkedList::from([0]);

    for string in sequence {
        let s = string;

        if let Some((from, to)) = s.split_once("->") {
            let from = from.parse::<u8>()?;
            let to = to.parse::<u8>()?;
            replace_in(&mut display, from, to);
        } else if let Some(operand) = s.strip_prefix('*') {
            let n = operand.parse::<u8>()?;
            mult(&mut display, n);
        } else if let Some(operand) = s.strip_prefix('/') {
            let n = operand.parse::<u8>()?;
            div(&mut display, n);
        } else if s == "oct" {
            let dec = list_to_dec(&mut display);
            replace_with(&mut display, oct(dec));
        } else if s == "bksp" {
            bksp(&mut display);
        } else {
            let digit = s.parse::<u8>()?;
            let back = display.back().copied().unwrap_or(0);
            if back == 0 {
                display.pop_back();
            }
            display.push_front(digit);
        }
    }

    return Ok(list_to_dec(&mut display));
}

fn solve(input: &str) -> Result<(i64, i64), Box<dyn Error>> {
    let buttons: Vec<String> = input
        .trim()
        .split(' ')
        .map(|x| x.replace(&['[', ']'][..], ""))
        .collect();

    let mut options: Vec<Vec<String>> = Vec::new();
    let mut current: Vec<String> = Vec::new();
    build(&buttons, 3, &mut current, &mut options);

    let mut set: HashSet<u32> = HashSet::new();

    for o in options {
        let v = check(&o)?;
        set.insert(v);
    }

    let mut options2: Vec<Vec<String>> = Vec::new();
    let mut current2: Vec<String> = Vec::new();
    let mut set2: HashSet<u32> = HashSet::new();
    build_part2(&buttons, &mut current2, &mut options2, &mut set2);

    let mut part1: i64 = 0;
    let mut part2: i64 = 0;
    for o in set {
        part1 += o as i64;
    }
    for o in set2 {
        part2 += o as i64;
    }

    return Ok((part1 as i64, part2));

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
