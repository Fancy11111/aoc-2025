use std::{fmt, fs::read_to_string, io::Bytes};

pub fn day_a(path: &str) -> std::io::Result<u32> {
    let file_content = read_to_string(path)?;
    let zeroMark = b'0';
    let mut res: u32 = 0;
    println!("lines: {}\n", file_content.lines().count());
    for line in file_content.lines() {
        let mut biggest = (b'0', b'0');
        let bytes = line.as_bytes();
        for (i, f) in bytes.iter().enumerate() {
            for (j, s) in bytes.iter().enumerate() {
                if i >= j {
                    continue;
                }

                let new = (*f, *s);
                if new > biggest {
                    biggest = new;
                }
            }
        }
        println!("{} {}", biggest.0 - zeroMark, biggest.1 - zeroMark);
        res += (biggest.0 - zeroMark) as u32 * 10 + (biggest.1 - zeroMark) as u32;
    }
    Ok(res)
}

// TODO: day1_b
pub fn day_b(path: &str) -> std::io::Result<u64> {
    let file_content = read_to_string(path)?;
    let mut res: u64 = 0;
    let zero = b'0';
    println!("lines: {}\n", file_content.lines().count());
    for line in file_content.lines() {
        let bytes = line.as_bytes();
        let mut curr: u64 = 0;
        let base: u64 = 10;
        let mut start: usize = 0;
        let end = line.len();
        for pos in 0..12 {
            let mut biggest = 0;
            // print!("{pos}; {start} - {} - ", end - (12 - pos));
            for i in (start..=end - (12 - pos)).clone() {
                let v = bytes.get(i).copied().map(|x| x - zero).unwrap_or(0);
                if v > biggest {
                    biggest = v;
                    start = i + 1;
                }
            }
            curr += biggest as u64 * base.pow(11 - pos.try_into().unwrap_or(0));
            // println!("{biggest}");
        }
        // println!("{line}; {curr}");
        res += curr;
    }
    Ok(res)
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_a() {
        match day_a("data/day03.test.txt") {
            Ok(v) => assert_eq!(v, 357, "Expected test data result to be 11, got `{v}`"),
            Err(e) => unreachable!("Got error `{e}`"),
        };
    }

    #[test]
    fn test_b() {
        match day_b("data/day03.test.txt") {
            Ok(v) => assert_eq!(
                v, 3121910778619,
                "Expected test data result to be 31, got `{v}`"
            ),
            Err(e) => unreachable!("Got error `{e}`"),
        };
    }
}
