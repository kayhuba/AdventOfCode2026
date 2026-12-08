use std::io::{Result};
use regex::Regex;
use aoc::util::{example_input_files, input_file, read_lines};

fn index_to_block(index: usize, seed_len: usize) -> usize {
    // block_number = floor((sqrt(8 * (index - seed_len) + 1) - 1) / 2 + 1)
    let block_number = ((8 * (index - seed_len) + 1).isqrt() - 1) / 2 + 1;

    block_number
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

    /* idea:
            index in code -> index in code
    Block 0 0  -> 0
            1  -> 1
            2  -> 2
            3  -> 3
            4  -> 4 <-- this length is given by the seed length
            -------
    Block 1 5  -> 0
            -------
    Block 2 6  -> 2
            7  -> 1
            -------
    Block 3 8  -> 4
            9  -> 3
            10 -> 2
            -------
    Block 4 11 -> 6
            12 -> 5
            13 -> 4
            14 -> 3
            -------
    Block 5 15 -> 8
            ...

    When we examine this carefully, the first element of a block maps to (block_num - 1) * 2

    So for any given index, we need to know the block number it is contained in. For that purpose,
    we use the Gauss sum formula, because e.g. Block 4 starts at seed_len + 1 + 2 + 3 = 11 .
    11 would be the index we are looking for, so we do

    index - seed_Len = n*(n+1)/2 -> n + 1 = block_number

    block_number = floor((sqrt(8 * (index - seed_len) + 1) - 1) / 2 + 1)

    Once we know the mapping of the first element of the block, we find the block for that value
    and continue doing so, until we end up in the seed.
    We have to do that for every single element of the password length.

    */

    password_start += 100000000000000;
    let mut result = String::with_capacity(password_length);
    for i in 0..password_length {
        let mut index = password_start + i - 1;
        while index >= seed.len() {
            let block_number = index_to_block(index, seed.len());
            let block_start_index = (block_number - 1) * block_number / 2 + seed.len();
            let block_start_reference = (block_number - 1) * 2;
            let index_reference = block_start_reference - (index - block_start_index);

            index = index_reference;
        }

        result.push(seed.chars().nth(index).unwrap());
    }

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