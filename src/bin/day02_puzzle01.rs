use std::io::{Result};
use aoc::util::{day_from_exename, puzzle_from_exename, read_lines};

const ORDER: &str = "roygbv";

fn solve_puzzle(lines: Vec<String>) -> Result<()> {
    let mut position = 0;

    lines.iter().for_each(|program| {
        let distances: usize = program
            .chars()
            .map(|command| {
                let index = ORDER.find(command).unwrap();
                let distance = (ORDER.len() - position + index) % ORDER.len();
                let distance = if distance == 0 {ORDER.len()} else {distance};
                position = index;
                distance
            })
            .sum();

        println!("Result: '{program}': {distances}");
    });

    Ok(())
}

fn main() -> Result<()> {
    let day_part = day_from_exename()?;
    let puzzle_part = puzzle_from_exename()?;
    let lines = read_lines(format!("./input/example_{day_part}_{puzzle_part}.txt"))?;
    solve_puzzle(lines)?;

    let lines = read_lines(format!("./input/{}.txt", day_part))?;
    solve_puzzle(lines)
}