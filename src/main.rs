use std::fs;
use std::io;

fn travel_distance(contents: &str) -> Option<i64> {
    let pattern_chars: Vec<char> = "roygbv".chars().collect();
    let mut res = 0_i64;
    let mut curr = 0;

    for c in contents.chars() {
        for i in 1..=6 {
            let next = (curr + i) % 6;
            if c == pattern_chars[next] {
                curr = next;
                res += i as i64;
                break;
            }
        }
    }

    Some(res)
}

fn rearranged_travel_distance(contents: &str) -> Option<i64> {
    let pattern_chars: Vec<char> = "roygbv".chars().collect();
    let mut counts = [0_i64; 6];

    for c in contents.chars() {
        if let Some(index) = pattern_chars.iter().position(|&color| color == c) {
            counts[index] += 1;
        }
    }

    let mut curr = 0;
    let mut res = 0_i64;

    loop {
        let mut chosen = None;

        for i in (1..=6).rev() {
            let next = (curr + i) % 6;
            if counts[next] > 0 {
                chosen = Some((i, next));
                break;
            }
        }

        let Some((distance, next)) = chosen else {
            break;
        };

        counts[next] -= 1;
        curr = next;
        res += distance as i64;
    }

    Some(res)
}

fn main() -> io::Result<()> {
    let contents =
        fs::read_to_string("/Users/chhayankkumar/Desktop/advent-of-code-2026/src/path.txt")?;
    println!(
        "Part 1: {}",
        travel_distance(&contents).unwrap_or(0)
    );
    println!(
        "Part 2: {}",
        rearranged_travel_distance(&contents).unwrap_or(0)
    );
    Ok(())
}


