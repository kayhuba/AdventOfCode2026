use std::collections::{HashMap, HashSet};
use std::io::{Result};
use std::sync::LazyLock;
use regex::Regex;
use aoc::util::{example_input_files, input_file, read_lines};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Eq, Ord)]
struct Literal(isize, isize);

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord)]
struct Reference(String);

#[derive(Debug, PartialEq, PartialOrd, Eq, Ord)]
enum Instruction {
    At(Literal),
    From(Literal, Reference),
    Between(Reference, Reference),

    // required for puzzle02 - the "inverse" of Between
    // Note: While "Between" is not directional, "Extend" is!
    // The result of Between(A, B) and Between(B, A) is the same
    // The result of Extend(A, B) and Extend(B, A) is *not* the same
    Extend(Reference, Reference)
}

static IS_DEBUG: bool = false;
macro_rules! DBG_PRINT {
    () => {
        if IS_DEBUG {
            println!()
        }
    };
    ($($arg:tt)*) => {{
        if IS_DEBUG {
            println!($($arg)*);
        }
    }}
}

fn resolve_first_working(name: &str, location_map: &HashMap<String, Vec<Instruction>>, path: &mut HashSet<String>, cache: &mut HashMap<String, Option<(isize, isize)>>) -> Option<(isize, isize)> {
    if let Some(&cached) = cache.get(name) {
        return cached;
    }

    if !path.insert(name.to_owned()) {
        return None;
    }

    let result = location_map.get(name)?
        .iter()
        .find_map(|instruction| {
            resolve(name, instruction, location_map, path, cache)
        });

    path.remove(name);
    if result.is_some() {
        cache.insert(name.to_owned(), result);
    }

    DBG_PRINT!("First working for {}: {}", name, result.is_some());

    result
}

fn resolve(name: &str, instruction: &Instruction, location_map: &HashMap<String, Vec<Instruction>>, resolution_history_set: &mut HashSet<String>, cache: &mut HashMap<String, Option<(isize, isize)>>) -> Option<(isize, isize)> {
    match instruction {
        Instruction::At (Literal(x, y)) => {
            DBG_PRINT!("{} is {:?}", name, instruction);

            Some((*x, *y))
        },
        Instruction::From (
            Literal(relative_location_x, relative_location_y),
            Reference(reference)
        ) => {
            DBG_PRINT!("{} is {:?} ({})", name, instruction, reference);

            let resolved = resolve_first_working(reference, location_map, resolution_history_set, cache);
            if resolved.is_none() {
                std::hint::black_box(&resolved); // breakpoint here
            }

            DBG_PRINT!("{} is {:?}. Result: {}", name, instruction, resolved.is_some());

            let (reference_location_x, reference_location_y) = resolved?;

            Some((reference_location_x + relative_location_x, reference_location_y + relative_location_y))
        },
        Instruction::Between (
            Reference(reference_a),
            Reference(reference_b)
        ) => {
            DBG_PRINT!("{} is {:?} ({}, {})", name, instruction, reference_a, reference_b);

            let resolved_a = resolve_first_working(reference_a, location_map, resolution_history_set, cache);
            let resolved_b = resolve_first_working(reference_b, location_map, resolution_history_set, cache);

            if resolved_a.is_none() || resolved_b.is_none() {
                std::hint::black_box(&resolved_a); // breakpoint here
            }

            DBG_PRINT!("{} is {:?}. Result: {} {}", name, instruction, resolved_a.is_some(), resolved_b.is_some());

            let (a_location_x, a_location_y) = resolved_a?;
            let (b_location_x, b_location_y) = resolved_b?;

            Some(((a_location_x + b_location_x) / 2, (a_location_y + b_location_y) / 2))
        },
        Instruction::Extend (
            Reference(reference_a),
            Reference(reference_b)
        ) => {
            DBG_PRINT!("{} is {:?} ({}, {})", name, instruction, reference_a, reference_b);

            let resolved_a = resolve_first_working(reference_a, location_map, resolution_history_set, cache);
            let resolved_b = resolve_first_working(reference_b, location_map, resolution_history_set, cache);

            if resolved_a.is_none() || resolved_b.is_none() {
                std::hint::black_box(&resolved_a); // breakpoint here
            }

            DBG_PRINT!("{} is {:?}. Result: {} {}", name, instruction, resolved_a.is_some(), resolved_b.is_some());

            let (a_location_x, a_location_y) = resolved_a?;
            let (b_location_x, b_location_y) = resolved_b?;

            Some((2 * b_location_x - a_location_x, 2 * b_location_y - a_location_y))
        }
    }
}

static PATTERN_AT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"at (\d+),(\d+)").unwrap());
static PATTERN_FROM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"([+-]\d+),([+-]\d+) from ([A-Z]+)").unwrap());
static PATTERN_BETWEEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"between ([A-Z]+) and ([A-Z]+)").unwrap());

fn append_rule(location_map: &mut HashMap<String, Vec<Instruction>>, name: &str, instruction: Instruction) {
    if let Some(value) = location_map.get_mut(name) {
        if !value.iter().any(|instruction| matches!(instruction, Instruction::At(..))) {
            value.push(instruction);
        }
    } else {
        location_map.insert(name.to_string(), vec![instruction]);
    }
}

fn parse_instruction(name: &str, instruction: &str, location_map: &mut HashMap<String, Vec<Instruction>>) {
    if let Some(captures) = PATTERN_AT.captures(instruction) {
        assert!(name.len() > 0);
        append_rule(location_map, name, Instruction::At(Literal(captures[1].parse().unwrap(), captures[2].parse().unwrap())));
        return;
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

        let name_b = &captures[3];

        assert!(name.len() > 0);
        assert!(name_b.len() > 0);
        assert!(diff_x > -100000 && diff_x < 100000);
        assert!(diff_y > -100000 && diff_y < 100000);

        append_rule(location_map, name, Instruction::From(Literal(diff_x, diff_y), Reference(name_b.to_string())));
        append_rule(location_map, name_b, Instruction::From(Literal(-diff_x, -diff_y), Reference(name.to_string())));

        return;
    }

    if let Some(captures) = PATTERN_BETWEEN.captures(instruction) {
        let name_a = &captures[1];
        let name_b = &captures[2];
        let name_c = name;

        assert!(name_a.len() > 0);
        assert!(name_b.len() > 0);
        assert!(name_c.len() > 0);

        let a: Reference = Reference(name_a.to_string());
        let b: Reference = Reference(name_b.to_string());
        let c: Reference = Reference(name_c.to_string());
        append_rule(location_map, name, Instruction::Between(a.clone(), b.clone()));
        append_rule(location_map, name_b, Instruction::Extend(a.clone(), c.clone()));
        append_rule(location_map, name_a, Instruction::Extend(c.clone(), b.clone()));

        return;
    }
}

fn solve_puzzle(lines: Vec<String>, is_example: bool) -> Result<()> {
    let mut location_map: HashMap<String, Vec<Instruction>> = HashMap::new();
    for line in lines {
        let mut split_result = line.split(" is ");
        let name = split_result.next().unwrap();
        let instruction_str = split_result.next().unwrap();
        parse_instruction(name, instruction_str, &mut location_map);
    }

    for instructions in location_map.values_mut() {
        instructions.sort();
    }

    let resolve_for = if is_example { "SHOVEL" } else { "X" };
    let (object_x, object_y) = resolve_first_working(resolve_for, &location_map, &mut HashSet::new(), &mut HashMap::new()).unwrap();

    println!("Result: The {resolve_for} is at {object_x},{object_y}");
    Ok(())
}

fn main() -> Result<()> {
    for example in example_input_files(None)? {
        println!("{}", example.display());
        let lines = read_lines(example)?;
        // solve_puzzle(lines, true)?;
    }

    println!("Main input file");
    let lines = read_lines(input_file()?)?;
    solve_puzzle(lines, false)?;

    Ok(())
}