use std::fs;
use std::io;

fn travel_distance(contents: &str) -> Option<i64> {
    let pattern = "roygbv";
    let pattern_chars: Vec<char> = pattern.chars().collect();
    let mut curr = 0;
    let mut res = 0_i64;

    for c in contents.chars() {
        for i in 1..=6 {
            let next = (curr + i) % pattern_chars.len();
            if c == pattern_chars[next] {
                curr = next;
                res += i as i64;
                break;
            }
        }
    }

    Some(res)
}

fn main() -> io::Result<()> {
    let contents =
        fs::read_to_string("/Users/chhayankkumar/Desktop/advent-of-code-2026/src/path.txt")?;
    println!("{}", travel_distance(&contents).unwrap_or(0));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::travel_distance;

    #[test]
    fn solves_examples() {
        assert_eq!(travel_distance("obbvb"), Some(16));
        assert_eq!(travel_distance("roygbv"), Some(11));
        assert_eq!(travel_distance("vbgyor"), Some(30));
        assert_eq!(travel_distance("vvvvvv"), Some(35));
    }
}