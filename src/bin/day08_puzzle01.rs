use std::io::{Result};
use regex::Regex;
use aoc::util::{example_input_files, input_file, read_lines};

fn last_addition_step(start_length: usize, total_length: usize) -> usize {
    // we use the Gauss sum formula to calculate the last step size
    // Total = n(n+1)/2 = (first_value + last_value) * (last_value - first_value + 1) / 2
    // resolved for last_value, that means:
    // last_value = (sqrt((2*first_value - 1)^2 + 8 * Total)) / 2
    let last_value = ((2 * start_length - 1).pow(2) + 8 * total_length).isqrt() / 2;

    last_value
}

fn reverse(code: String) -> String {
    code.chars().rev().collect::<String>()
}

fn solve_puzzle(lines: Vec<String>, is_example: bool) -> Result<()> {
    let mut seed: String = "".to_string();
    let mut password_start: usize = 0;
    let mut password_length: usize = 0;
    for line in lines {
        if let Some(captures) = Regex::new(r"^Seed: (.*)").unwrap().captures(&line) {
            seed = captures[1].to_string();
        }

        if let Some(captures) = Regex::new(r"^Password start: (\d+)").unwrap().captures(&line) {
            password_start = captures[1].parse().unwrap();
        }

        if let Some(captures) = Regex::new(r"Password length: (\d+)").unwrap().captures(&line) {
            password_length = captures[1].parse().unwrap();
        }
    }

    let last_step_length = last_addition_step(seed.len(), seed.len() + password_start + password_length);

    let mut full_code: String = String::with_capacity(password_start + last_step_length);
    full_code.push_str(&seed);
    for i in 0..last_step_length {
        full_code.push_str(&reverse(full_code[i..2*i+1].to_string()))
    }

    println!("{full_code}");
    let result = &full_code[password_start - 1..password_start + password_length - 1];
    println!("Result: {result}");
    Ok(())
}

fn main() -> Result<()> {
    for example in example_input_files(None)? {
        println!("{}", example.display());
        let lines = read_lines(example)?;
        solve_puzzle(lines, true)?;
    }

    println!("Main input file");
    let lines = read_lines(input_file()?)?;
    solve_puzzle(lines, false)?;

    Ok(())
}