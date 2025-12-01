use std::{fmt, fs::read_to_string};

#[derive(Debug, Clone)]
struct FileFormatError;

impl fmt::Display for FileFormatError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Unexpected file format")
    }
}

enum Direction {
    Left,
    Right,
    None,
}

pub fn day01_a(path: &str) -> std::io::Result<u32> {
    let file_content = read_to_string(path)?;
    let mut position: i32 = 50;
    let mut res: u32 = 0;
    for line in file_content.lines() {
        if line.len() < 2 {
            println!("line too short");
            continue;
        }
        let direction = if let Some(dir) = line.get(0..1) {
            match dir {
                "R" => Direction::Right,
                "L" => Direction::Left,
                _ => Direction::None,
            }
        } else {
            Direction::None
        };

        if let Direction::None = direction {
            continue;
        }

        let num: i32 = line.get(1..).unwrap().parse().unwrap();

        position = match direction {
            Direction::Left => position - num,
            Direction::Right => position + num,
            Direction::None => position,
        };

        position = (position + 100) % 100;
        if position == 0 {
            res += 1;
        }
    }

    Ok(res)
}

// TODO: day1_b
pub fn day01_b(path: &str) -> std::io::Result<u32> {
    let file_content = read_to_string(path)?;
    let mut position: i32 = 50;
    let mut res: u32 = 0;
    for line in file_content.lines() {
        if line.len() < 2 {
            // println!("line too short");
            continue;
        }
        let direction = if let Some(dir) = line.get(0..1) {
            match dir {
                "R" => Direction::Right,
                "L" => Direction::Left,
                _ => Direction::None,
            }
        } else {
            Direction::None
        };

        if let Direction::None = direction {
            continue;
        }

        let num: i32 = line.get(1..).unwrap().parse().unwrap();

        let prev_pos = position;
        position = match direction {
            Direction::Left => position - (num % 100),
            Direction::Right => position + (num % 100),
            Direction::None => position,
        };

        let mut added: u32 = num.unsigned_abs() / 100;
        // println!("{num} - {full_rots}");

        let mut trimmed_pos = position;
        while trimmed_pos < 0 {
            trimmed_pos += 100;
        }
        trimmed_pos = trimmed_pos % 100;

        if prev_pos != 0 {
            if let Direction::Right = direction {
                if num % 100 + prev_pos >= 100 {
                    added += 1;
                }
            } else if let Direction::Left = direction {
                if prev_pos - num % 100 <= 0 {
                    added += 1;
                }
            }
        }

        // if (added > 0) {
        // println!("{prev_pos} - {line} - {position} - |{trimmed_pos}| - +{added}");
        // }
        if prev_pos < 0 || prev_pos > 100 {
            println!("warning prev pos {prev_pos}");
        }
        position = trimmed_pos;

        res += added;
    }

    Ok(res)
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_day01a() {
        match day01_a("data/day01.test.txt") {
            Ok(v) => assert_eq!(v, 3, "Expected test data result to be 11, got `{v}`"),
            Err(e) => unreachable!("Got error `{e}`"),
        };
    }

    #[test]
    fn test_day01b() {
        match day01_b("data/day01.test.txt") {
            Ok(v) => assert_eq!(v, 7, "Expected test data result to be 31, got `{v}`"),
            Err(e) => unreachable!("Got error `{e}`"),
        };
    }

    #[test]
    fn test_day01b_own() {
        match day01_b("data/day01.own.txt") {
            Ok(v) => assert_eq!(v, 3, "Expected test data result to be 31, got `{v}`"),
            Err(e) => unreachable!("Got error `{e}`"),
        };
    }
}
