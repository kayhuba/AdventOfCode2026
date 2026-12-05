use std::io::{Result};
use std::sync::LazyLock;
use regex::{Regex};
use aoc::util::{example_input_files, input_file, read_lines};
use std::collections::{HashMap, HashSet};
use std::fmt;

#[derive(Clone, Copy, PartialEq)]
enum Button {
    Append { number: usize },
    Multiply { number: usize },
    Divide { number: usize },
    Replace { matching_digit: usize, replacement_digit: usize },
    Octalize,
    Back
}

impl fmt::Display for Button {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Button::Append { number } => write!(f, "[{}]", number),
            Button::Multiply { number } => write!(f, "[*{}]", number),
            Button::Divide { number } => write!(f, "[/{}]", number),
            Button::Replace { matching_digit, replacement_digit } => write!(f, "[{}->{}]", matching_digit, replacement_digit),
            Button::Octalize => write!(f, "[oct]"),
            Button::Back => write!(f, "[bksp]")
        }
    }
}

static OP_MATCH_REGEXES: LazyLock<Vec<Regex>> = LazyLock::new(|| {
   vec![
       Regex::new(r"^\[(\d)]$").unwrap(),       // Append
       Regex::new(r"^\[\*(\d)]$").unwrap(),     // Multiply
       Regex::new(r"^\[/(\d)]$").unwrap(),      // Divide
       Regex::new(r"^\[(\d)->(\d)]$").unwrap(), // Replace
       Regex::new(r"^\[oct]$").unwrap(),        // Octalize
       Regex::new(r"^\[bksp]$").unwrap()        // Back
   ]
});

fn tokenize(line: &str) -> Result<Vec<Button>> {
    let ops = line.split(" ");
    let buttons: Vec<Button> = ops.map(|op| {
        OP_MATCH_REGEXES
            .iter()
            .enumerate()
            .find_map(|(index, regex)| {
                regex.captures(op).map(|captures| {
                    match index {
                        0 => Button::Append {
                            number: captures.get(1)
                                .map(|capture| capture.as_str().parse::<usize>().unwrap())
                                .unwrap()
                        },
                        1 => Button::Multiply {
                            number: captures.get(1)
                                .map(|capture| capture.as_str().parse::<usize>().unwrap())
                                .unwrap()
                        },
                        2 => Button::Divide {
                            number: captures.get(1)
                                .map(|capture| capture.as_str().parse::<usize>().unwrap())
                                .unwrap()
                        },
                        3 => Button::Replace {
                            matching_digit: captures.get(1)
                               .map(|capture| capture.as_str().parse::<usize>().unwrap())
                               .unwrap(),
                            replacement_digit: captures.get(2)
                               .map(|capture| capture.as_str().parse::<usize>().unwrap())
                               .unwrap()
                        },
                        4 => Button::Octalize,
                        5 => Button::Back,
                        other => panic!("Unknown button: {}", other)
                    }
                })
            })
            .unwrap()
    }).collect();

    Ok(buttons)
}

fn execute_button_press(display: usize, op: Button) -> usize {
    match op {
        Button::Append { number } => display * 10 + number,
        Button::Multiply { number } => display * number,
        Button::Divide { number } => display / number,
        Button::Replace { matching_digit, replacement_digit } => {
            display.to_string()
                .replace(
                    &matching_digit.to_string(),
                    &replacement_digit.to_string())
                .parse()
                .unwrap()
        },
        Button::Octalize => {
            format!("{:o}", display).parse().unwrap()
        },
        Button::Back => display / 10
    }
}

fn recurse_buttons(obtainable_numbers: &mut HashMap<usize, Vec<Vec<Button>>>,
                   visited_numbers: &mut HashSet<usize>,
                   current_number: usize,
                   current_combination: &[Button],
                   buttons: &[Button],
                   button: &Button
) {
    let mut new_number = execute_button_press(current_number, *button);

    // two abort conditions (the order matters!):
    // 1. the number cannot be bigger than 9999 - if it is, we restore the previous number (no op)
    if new_number > 9999 {
        new_number = current_number;
    }

    // 2. in our recursion, we've seen a number before -> we have a loop of ops that lead to the same number. break the loop
    if visited_numbers.contains(&new_number) {
        return
    }

    let current_number = new_number;

    let mut current_combination = current_combination.to_vec();
    current_combination.push(*button);

    obtainable_numbers
        .entry(current_number)
        .or_default()
        .push(current_combination.clone());
    visited_numbers.insert(current_number);

    for button in buttons {
        recurse_buttons(obtainable_numbers,
                        visited_numbers,
                        current_number,
                        &current_combination,
                        buttons,
                        button);
    }
}

fn solve_puzzle(lines: Vec<String>) -> Result<()> {
    let buttons: Vec<Button> = tokenize(lines.first().unwrap())?;
    let starting_buttons: Vec<Button> = buttons
        .iter()
        .filter(|button| {
            matches!(button, Button::Append {..}) ||
            matches!(button, Button::Replace {..})
        })
        .cloned()
        .collect();

    let mut obtainable_numbers: HashMap<usize, Vec<Vec<Button>>> = HashMap::new();

    // let's not forget the "no button pressed" 0...
    obtainable_numbers.insert(0, vec![vec![]]);

    // For the second puzzle, we need to improve the abort conditions and we go recursive
    // the idea is, to carry a map with us consisting of a number we reached, and
    // what op we used to reach it. If we reach it again with the same op, we stop recursing
    starting_buttons
        .iter()
        .for_each(|start_button| {
            let mut visited_numbers = HashSet::new();
            visited_numbers.insert(0);

            recurse_buttons(&mut obtainable_numbers,
                            &mut visited_numbers,
                            0,
                            &vec![],
                            &buttons,
                            start_button
            );
        });

    // sort for output
    let mut obtainable_number_sorted: Vec<_> = obtainable_numbers.iter().collect();
    obtainable_number_sorted
        .sort_by(|a, b| { a.0.cmp(&b.0) });

    let debug = false;
    let sum = obtainable_number_sorted
        .iter()
        .fold(0, |sum, (number, button_combinations)| {
            if debug {
                let buttons_as_text = button_combinations
                    .first()
                    .map(|buttons| {
                        buttons.iter().map(ToString::to_string).collect::<Vec<String>>()
                    })
                    .unwrap_or_default()
                    .join("");
                println!("{}: {}", number, buttons_as_text);
            }
            sum + *number
        }
    );

    println!("Result: {sum}");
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