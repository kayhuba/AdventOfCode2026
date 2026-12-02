use std::io::{Result};
use aoc::util::{day_from_exename, puzzle_from_exename, read_lines};

const COLOR_ORDER: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn color_to_index(color: char) -> usize {
    COLOR_ORDER.iter().position(|&c| c == color).unwrap()
}

fn find_next_best_command(color_amount: &[usize; 6], position: isize) -> Option<usize> {
    // walk backwards from position to 0 then continue with 5. Max: 6 steps
    for i in 0..COLOR_ORDER.len() as isize - 1 {
        let color_index: usize = ((position - i + COLOR_ORDER.len() as isize) % COLOR_ORDER.len() as isize) as usize;

        if color_amount[color_index] > 0 {
            return Some(color_index);
        }
    }

    None
}

fn solve_puzzle(lines: Vec<String>) -> Result<()> {
    lines.iter().for_each(|program| {
        // count how much we have per command
        let mut color_amount: [usize; 6] = [0, 0, 0, 0, 0, 0];
        program.chars().for_each(|command| {
            let index = color_to_index(command);
            color_amount[index] += 1;
        });

        let mut position = 0;

        let distances_and_reordered_program = program
            .chars()
            .map(|_| {
                // find the next best command for a given position
                let next_best_command = find_next_best_command(&color_amount, position);
                let next_best_command: usize = next_best_command.unwrap();

                color_amount[next_best_command] -= 1;

                let distance = (COLOR_ORDER.len() as isize - position + next_best_command as isize) % COLOR_ORDER.len() as isize;
                let distance = if distance == 0 {COLOR_ORDER.len() as isize} else {distance};

                position = next_best_command as isize;

                (COLOR_ORDER[next_best_command], distance)
            });

        let (reordered_program, distances): (Vec<_>, Vec<_>) = distances_and_reordered_program.unzip();
        let reordered_program: String = reordered_program.iter().collect();
        let distance: isize = distances.iter().sum();

        println!("Result: '{program}' -> '{reordered_program}': {distance}");
    });

    Ok(())
}

fn main() -> Result<()> {
    let day_part = day_from_exename()?;
    let puzzle_part = puzzle_from_exename()?;
    let lines = read_lines(format!("./input/example_{day_part}_{puzzle_part}.txt"))?;
    solve_puzzle(lines);

    let lines = read_lines(format!("./input/{}.txt", day_part))?;
    solve_puzzle(lines)
}