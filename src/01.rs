use std::collections::HashMap;
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() -> Result<(), Box<dyn Error>> {
    let file = File::open("/Users/chhayankkumar/Desktop/advent-of-code-2026/src/numbers.txt")?;
    let reader = BufReader::new(file);
    let mut mp:HashMap<i32,i32 > = HashMap::new();
    for line in reader.lines() {
        let line = line?;
        // Skip empty lines if needed
        if line.trim().is_empty() {
            continue;
        }
        let num: i32 = line.trim().parse()?;
        *mp.entry(num).or_insert(0) += 1;
    }

    let mut arr:Vec<(i32, i32)> = mp.iter().map(|(key, value)| (*value, *key)).collect();
    arr.sort_by_key(|t| -1*t.0);


    println!("a: {:?}", arr[0].1);
    println!("b: {:?}", arr[1].1);
    println!("c: {:?}", arr[2].1);
    let a = arr[0].1;
    let b = arr[1].1;
    let c = arr[2].1;
    println!("c: {:?}", a*b*c);

    Ok(())
}