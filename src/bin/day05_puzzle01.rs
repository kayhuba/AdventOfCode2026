use std::io::{Result};
use std::sync::LazyLock;
use regex::{Regex, RegexSet};
use aoc::util::{example_input_files, input_file, read_lines};
use std::collections::HashMap;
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

fn tokenize(line: &str) -> Result<Vec<(Button)>> {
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

    macro_rules! add_to_numbers {
        ($number:expr, $buttons:expr) => {
            let buttons = $buttons;
            if !obtainable_numbers.contains_key(&$number) {
                let buttons_as_text = buttons.iter().map(|button| button.to_string()).collect::<Vec<String>>().join("");
//                 println!("{}: {}", $number, buttons_as_text);
            }

            obtainable_numbers
                .entry($number)
                .or_default()
                .push(buttons);
        };
    }

    starting_buttons
        .iter()
        .for_each(|start_button| {
            let button_combination = vec![*start_button];
            let display = 0;
            let display = execute_button_press(display, *start_button);
            add_to_numbers!(display, button_combination);

            buttons.iter().for_each(|button_one| {
                let button_combination = vec![*start_button, *button_one];
                let display = button_combination.iter().fold(0, |acc, button| {
                    execute_button_press(acc, *button)
                });
                add_to_numbers!(display, button_combination);

                buttons.iter().for_each(|button_two| {
                    let button_combination = vec![*start_button, *button_one, *button_two];
                    let display = button_combination.iter().fold(0, |acc, button| {
                        execute_button_press(acc, *button)
                    });
                    add_to_numbers!(display, button_combination);
                });
            });
        });

    // sort for output
    let mut obtainable_number_sorted: Vec<_> = obtainable_numbers.iter().collect();
    obtainable_number_sorted
        .sort_by(|a, b| { a.0.cmp(&b.0) });

    let sum = obtainable_number_sorted
        .iter()
        .fold(0, |sum, (number, button_combinations)| {
            let buttons_as_text = button_combinations
                .first()
                .map(|buttons| {
                    buttons.iter().map(ToString::to_string).collect::<Vec<String>>()
                })
                .unwrap_or_default()
                .join("");
            println!("{}: {}", number, buttons_as_text);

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