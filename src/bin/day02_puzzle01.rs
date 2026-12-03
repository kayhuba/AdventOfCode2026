use std::io::{Result};
use aoc::util::{example_input_files, input_file, read_lines};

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
    for example in example_input_files(None)? {
        println!("{}", example.display());
        let lines = read_lines(example)?;
        solve_puzzle(lines)?;
    }

    println!("Main input file");
    let lines = read_lines(input_file()?)?;
    solve_puzzle(lines)?;

    Ok(())
}