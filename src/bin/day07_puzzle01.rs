use std::collections::HashMap;
use std::io::{Result};
use std::sync::LazyLock;
use regex::Regex;
use aoc::util::{example_input_files, input_file, read_lines};

#[derive(Debug, Clone, Copy)]
struct Literal(isize, isize);

#[derive(Debug, Clone)]
struct Reference(String);

#[derive(Debug)]
enum Instruction {
    At(Literal),
    From(Literal, Reference),
    Between(Reference, Reference)
}

fn resolve(instruction: &Instruction, location_map: &HashMap<String, Instruction>) -> (isize, isize) {
    match instruction {
        Instruction::At (Literal(x, y)) => (*x, *y),
        Instruction::From (
            Literal(relative_location_x, relative_location_y),
            Reference(reference)
        ) => {
            let (reference_location_x, reference_location_y) = resolve(location_map.get(reference).unwrap(), location_map);
            (reference_location_x + relative_location_x, reference_location_y + relative_location_y)
        },
        Instruction::Between (
            Reference(reference_a),
            Reference(reference_b)
        ) => {
            let (a_location_x, a_location_y) = resolve(location_map.get(reference_a).unwrap(), location_map);
            let (b_location_x, b_location_y) = resolve(location_map.get(reference_b).unwrap(), location_map);

            ((a_location_x + b_location_x) / 2, (a_location_y + b_location_y) / 2)
        }
    }
}

static PATTERN_AT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"at (\d+),(\d+)").unwrap());
static PATTERN_FROM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"([+-]\d+),([+-]\d+) from ([A-Z]+)").unwrap());
static PATTERN_BETWEEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"between ([A-Z]+) and ([A-Z]+)").unwrap());

fn parse_instruction(instruction: &str) -> Option<Instruction> {
    if let Some(captures) = PATTERN_AT.captures(instruction) {
        return Some(Instruction::At(Literal(captures[1].parse().unwrap(), captures[2].parse().unwrap())));
    }

    if let Some(captures) = PATTERN_FROM.captures(instruction) {
        let diff_x: isize = if captures[1].starts_with("+") {
            captures[1][1..].parse().unwrap()
        } else {
            captures[1].parse().unwrap()
        };

        let diff_y: isize = if captures[2].starts_with("+") {
            captures[2][1..].parse().unwrap()
        } else {
            captures[2].parse().unwrap()
        };

        return Some(Instruction::From(Literal(diff_x, diff_y), Reference(captures[3].to_string())));
    }

    if let Some(captures) = PATTERN_BETWEEN.captures(instruction) {
        return Some(Instruction::Between(Reference(captures[1].to_string()), Reference(captures[2].to_string())));
    }

    None
}

fn solve_puzzle(lines: Vec<String>) -> Result<()> {
    let mut location_map: HashMap<String, Instruction> = HashMap::new();
    for line in lines {
        let mut split_result = line.split(" is ");
        let name = split_result.next().unwrap();
        let instruction_str = split_result.next().unwrap();
        let instruction = parse_instruction(instruction_str).unwrap();
        location_map.insert(name.to_string(), instruction);
    }

    let (shovel_x, shovel_y) = resolve(location_map.get("SHOVEL").unwrap(), &location_map);

    println!("Result: The shovel is at {shovel_x},{shovel_y}");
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