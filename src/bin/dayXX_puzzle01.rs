use std::io::{Result};
use aoc::util::{day_from_exename, puzzle_from_exename, read_lines};

fn solve_puzzle(lines: Vec<String>) -> Result<()> {
    let result = "";
    println!("Result: {result}");
    Ok(())
}

fn main() -> Result<()> {
    let day_part = day_from_exename()?;
    let puzzle_part = puzzle_from_exename()?;
    let lines = read_lines(format!("./input/example_{day_part}_{puzzle_part}.txt"))?;
    solve_puzzle(lines)

    // let lines = read_lines(format!("./input/{}.txt", day_part))?;
    // solve_puzzle(lines)
}