use std::io::{Result};
use aoc::util::{example_input_files, input_file, read_lines};

///
/// Determine, whether every `nth` character in barcode is the same
/// starting at position `offset`
///
/// Returns
/// 1. whether there is an always matching character
/// 2. what that character is -
///    Note: This can be `None`, in which case it means it's not
///          determined by the barcode and thus is arbitrary chooseable
fn check_nth_same(barcode: &Box<[char]>, offset: usize, nth: usize) -> Result<(bool, Option<char>)> {
    let mut matching_character: Option<char> = None;
    let mut result: bool = true;

    let mut i = offset;
    while i < barcode.len() {
        if matching_character == None {
            if barcode[i] != '?' {
                matching_character = Some(barcode[i]);
            }
        } else {
            if barcode[i] != '?' && matching_character.unwrap() != barcode[i] {
                result = false;
                break;
            }
        }

        i += nth;
    }

    Ok((result, matching_character))
}

fn solve_puzzle(lines: Vec<String>) -> Result<()> {
    let mut total_instruction_length = 0;
    for line in lines {
        let barcode: Box<[char]> = line.chars().collect();

        // idea:
        // we find the first match where every nth character is the same in the barcode (and what it is)
        // as soon as we found one, we start checking if every nth character with offset 1 is matching two (and what it is)
        // continue until you have a minimal pattern that matches
        let mut solved = false;
        let mut nth = 1;
        let mut instructions: Box<[char]> = vec!(' '; 0).into_boxed_slice();
        while nth < barcode.len() && !solved {
            let (result, matching_character) = check_nth_same(&barcode, 0, nth)?;
            if result {
                let matching_character = if matching_character == None {'?'} else {matching_character.unwrap()};
                // println!("Barcode '{}': nth={nth}, result={result}, matching={}", barcode.iter().collect::<String>(), matching_character);

                // we assume, we (will) solve it below!
                solved = true;
                instructions = vec!('?'; nth).into_boxed_slice();
                instructions[0] = matching_character;
                for i in 1..nth {
                    let (result, matching_character) = check_nth_same(&barcode, i, nth)?;
                    if !result {
                        // no, not solved after all
                        solved = false;
                        break;
                    }

                    let matching_character = if matching_character == None {'?'} else {matching_character.unwrap()};
                    instructions[i] = matching_character;
                }
            }
            nth += 1;
        }

        if !solved {
            println!("No repeating pattern found for {} - using barcode", barcode.iter().collect::<String>());
            instructions = barcode.clone();
        }

        total_instruction_length += instructions.len();
        println!("Solution for {}: {}", barcode.iter().collect::<String>(), instructions.iter().collect::<String>());
    }

    println!("Result: {total_instruction_length}");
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