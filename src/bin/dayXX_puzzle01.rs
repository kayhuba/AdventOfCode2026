use std::io::{Result};
use aoc::util::{example_input_files, input_file, read_lines};

fn solve_puzzle(lines: Vec<String>, is_example: bool) -> Result<()> {
    let result = "";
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