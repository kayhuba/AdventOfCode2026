use std::io::{Result};
use aoc::util::{example_input_files, input_file, read_lines};

fn solve_puzzle(lines: Vec<String>) -> Result<()> {
    // convert to unsigned integer list
    let mut numbers: Vec<u32> = lines.iter().map(|l| l.parse::<u32>().unwrap()).collect();

    // sort
    numbers.sort_unstable();

    // count + sort
    let s: &[u32] = &numbers;
    let same_number_chunks: Vec<&[u32]> = s
        .chunk_by(|a, b| a == b)
        .collect();

    let mut number_count: Vec<(u32, usize)> = same_number_chunks
        .iter()
        .map(|&same| (same[0], same.len()))
        .collect();

    // order by count ascending
    number_count.sort_unstable_by(|a, b| b.1.cmp(&a.1));

    // diag - chunks
    for chunk in same_number_chunks {
        let display = chunk
            .iter()
            .map(|n| n.to_string())
            .collect::<Vec<_>>().join(", ");
        println!("{display}");
    }

    // diag - sorted counts
    for count in &number_count {
        println!("{}, {}", count.0, count.1);
    }

    // calculate result
    let result = number_count
        .iter()
        .take(3)
        .map(|count| count.0)
        .reduce(|r, count| r * count)
        .unwrap();

    println!("Result: {result}");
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