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

pub fn day_a(path: &str) -> std::io::Result<u128> {
    let file_content = read_to_string(path)?;
    let mut res: u128 = 0;
    for pair in file_content.trim().split(',') {
        // print!("{pair} | ");
        print!("{pair} | \n");
        let pair = pair.split_once('-').unwrap_or(("0", "0"));
        let pair = (
            pair.0.parse::<u128>().unwrap_or(0),
            pair.1.parse::<u128>().unwrap_or(0),
        );
        for i in pair.0..=pair.1 {
            let as_str = i.to_string();
            let l = as_str.len();
            if as_str[0..(l / 2)] == as_str[(l / 2)..] {
                // print!("{i} - {} == {} | ", &as_str[0..(l / 2)], &as_str[(l / 2)..]);
                res += i;
            }
            // let mut log = 0;
            // let mut temp = i;
            // while temp != 0 {
            //     temp /= 10;
            //     log += 1;
            // }
            // if log % 2 != 0 {
            //     continue;
            // }
            // let half1 = i / 10u64.pow(log / 2);
            // let half2 = i % 10u64.pow(log / 2);
            // if half1 == half2 {
            //     res += i;
            // }
        }
        // println!();
    }
    Ok(res)
}

// TODO: day1_b
pub fn day_b(path: &str) -> std::io::Result<u32> {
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

        let trimmed_pos = position.rem_euclid(100);

        if prev_pos != 0 && (position >= 100 || position <= 0) {
            added += 1;
        }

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
    fn test_a() {
        match day_a("data/day02.test.txt") {
            Ok(v) => assert_eq!(
                v, 1227775554,
                "Expected test data result to be 11, got `{v}`"
            ),
            Err(e) => unreachable!("Got error `{e}`"),
        };
    }

    #[test]
    fn test_b() {
        match day_b("data/day02.test.txt") {
            Ok(v) => assert_eq!(v, 7, "Expected test data result to be 31, got `{v}`"),
            Err(e) => unreachable!("Got error `{e}`"),
        };
    }
}

// 222220-222224
// 222220
//
