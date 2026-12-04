use std::env;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::io::{BufRead, BufReader, Result, Error};
use regex::Regex;
use glob::glob;

const BASE_PATH: &str = "./input";

fn day_from_exename() -> Result<String> {
    let exe = env::current_exe()?;
    let name = exe.file_name().and_then(|s| s.to_str()).unwrap_or("?");
    let day_part: String = name.chars().take("dayxx".len()).collect();

    Ok(day_part)
}

fn puzzle_from_exename() -> Result<String> {
    let exe = env::current_exe()?;
    let name = exe.file_name().and_then(|s| s.to_str()).unwrap_or("?");
    let puzzle_re = Regex::new(r"day\d\d_(puzzle\d\d)").unwrap();
    let captures = puzzle_re.captures(name).ok_or_else(|| Error::other("Current executable is not named as expected in dayXX_puzzleYY"))?;
    let puzzle_part: String = captures[1].parse().unwrap();

    Ok(puzzle_part)
}

///
/// Check in the file system for example files for the day and puzzle of the current executable
///
/// Supported file patterns:
/// * `example.txt`
/// * `example_Y.txt`
/// * `example_YY.txt`
/// * `example_puzzleYY.txt`
/// * `example_puzzleYY_Z.txt`
/// * `example_puzzleYY_ZZ.txt`
///
pub fn example_input_files(filter: Option<&str>) -> Result<Vec<PathBuf>> {
    let day_part = day_from_exename()?;
    let puzzle_part = puzzle_from_exename()?;
    let example_base_path = format!("{BASE_PATH}/examples/{day_part}");

    let mut example_files: Vec<PathBuf> = glob(&format!("{example_base_path}/example.txt")).unwrap().flatten().collect();
    example_files.extend(glob(&format!("{example_base_path}/example_?.txt")).unwrap().flatten());
    example_files.extend(glob(&format!("{example_base_path}/example_??.txt")).unwrap().flatten());
    example_files.extend(glob(&format!("{example_base_path}/example_{puzzle_part}.txt")).unwrap().flatten());
    example_files.extend(glob(&format!("{example_base_path}/example_{puzzle_part}_?.txt")).unwrap().flatten());
    example_files.extend(glob(&format!("{example_base_path}/example_{puzzle_part}_??.txt")).unwrap().flatten());

    if filter.is_some() {
        let re = Regex::new(&format!(r"_{}\.txt", filter.unwrap())).unwrap();
        example_files = example_files.into_iter().filter(|path| re.is_match(path.to_str().unwrap())).collect();
    }

    Ok(example_files)
}

pub fn input_file() -> Result<String> {
    let day_part = day_from_exename()?;

    Ok(format!("{BASE_PATH}/{day_part}.txt"))
}

pub fn read_lines(path: impl AsRef<Path>) -> Result<Vec<String>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let lines = reader.lines();
    let lines: Vec<String> = lines.map(|l| l.unwrap()).collect();

    Ok(lines)
}

