use std::env;
use std::fs::File;
use std::path::Path;
use std::io::{BufRead, BufReader, Result};

pub fn day_from_exename() -> Result<String> {
    let exe = env::current_exe()?;
    let name = exe.file_name().and_then(|s| s.to_str()).unwrap_or("?");
    let day_part: String = name.chars().take("dayxx".len()).collect();

    Ok(day_part)
}

pub fn puzzle_from_exename() -> Result<String> {
    let exe = env::current_exe()?;
    let name = exe.file_name().and_then(|s| s.to_str()).unwrap_or("?");
    let puzzle_part: String = name.chars().take("puzzlexx".len()).collect();

    Ok(puzzle_part)
}

pub fn read_lines(path: impl AsRef<Path>) -> Result<Vec<String>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let lines = reader.lines();
    let lines: Vec<String> = lines.map(|l| l.unwrap()).collect();

    Ok(lines)
}

