use std::io::{Result};
use aoc::util::{example_input_files, input_file, read_lines};
use std::cmp::{max};

fn read_forest(lines: Vec<String>) -> (usize, Box<[char]>) {
    // 2D array
    let mut forest: Box<[char]> = vec![' '; lines[0].len() * lines[0].len()].into_boxed_slice();
    let mut offset = 0;
    lines.iter().for_each(|line| {
        line.chars().for_each(|tree| {
            forest[offset] = tree;
            offset += 1
        });
    });

    (lines[0].len(), forest)
}

fn print_forest(forest_square_size: usize, forest: &[char]) {
    for y in 0..forest_square_size {
        for x in 0..forest_square_size {
            print!("{}", forest[y * forest_square_size + x]);
        }
        println!();
    }
}

/*
fn print_square(forest_square_size: usize, start_x: usize, start_y: usize, width: usize) {
    for y in 0..forest_square_size {
        for x in 0..forest_square_size {
            if (y == start_y && x == start_x) ||
                (y == start_y && x == start_x + width) ||
                (y == start_y + width && x == start_x) ||
                (y == start_y + width && x == start_x + width) {
                print!("#");
            } else {
                print!(".");
            }
        }
        println!();
    }
}
// */

fn solve_puzzle(lines: Vec<String>) -> Result<()> {
    let (forest_square_size, forest) = read_forest(lines);
    print_forest(forest_square_size, &forest);

    macro_rules! xy {
        ($x:expr, $y:expr) => {{$y * forest_square_size + $x}}
    }

    // solution plan: scan every line, every spot from top left to bottom right
    // and find squares
    let mut squares_found: usize = 0;
    for y in 0..forest_square_size - 1 {
        for x in 0..forest_square_size - 1 {
            if forest[xy!(x, y)] == '#' {
                // for every tree, span squares to the right and bottom
                // as many times as possible
                for i in 1..forest_square_size - max(x,y) {
                    if forest[xy!(x + i, y)] == '#' && forest[xy!(x, y + i)] == '#' && forest[xy!(x + i, y + i)] == '#' {
                        // println!();
                        // print_square(forest_square_size, x, y, i);
                        squares_found += 1;
                    }
                }
            }
        }
    }

    let result = squares_found;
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