use std::io::{Result};
use aoc::util::{example_input_files, input_file, read_lines};
use std::cmp::{min};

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
                for i in 1..forest_square_size - min(x,y) {
                    // grid-aligned squares
                    if x + i < forest_square_size && y + i < forest_square_size && forest[xy!(x + i, y)] == '#' && forest[xy!(x, y + i)] == '#' && forest[xy!(x + i, y + i)] == '#' {
                        // println!();
                        // print_square(forest_square_size, x, y, i);
                        squares_found += 1;
                    }

                    macro_rules! check_bounds {
                        ($x_or_y:expr) => {
                            if $x_or_y >= forest_square_size {
                                continue;
                            }
                        }
                    }

                    // rotation
                    // square width w = i + 1
                    // r = 1..(w -1) = 1..i
                    // v1 = r
                    // v2 = w - r - 1 = i + 1 - r - 1 = i - r
                    //
                    // formulas for the four points:
                    // * A: x, y (we already checked above, doesn't matter anymore)
                    // * B: x + v1, y + v2
                    // * C: x + v1 - v2, y + v1 + v2
                    // * D: x - v2, y + v1
                    for r in 1..i {
                        let v1 = r;
                        let v2 = i - r;

                        if x < v2 {
                            continue;
                        }

                        let bx = x + v1;
                        let by = y + v2;
                        let cx = x + v1 - v2;
                        let cy = y + v1 + v2;
                        let dx = x - v2;
                        let dy = y + v1;

                        check_bounds!(bx);
                        check_bounds!(by);
                        check_bounds!(cx);
                        check_bounds!(cy);
                        check_bounds!(dx);
                        check_bounds!(dy);

                        if forest[xy!(bx, by)] == '#' && forest[xy!(cx, cy)] == '#' && forest[xy!(dx, dy)] == '#' {
                            squares_found += 1;
                        }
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