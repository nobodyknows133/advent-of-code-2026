use std::fs;
use std::io;

fn minimum_instructions(barcode: &[char]) -> usize {
    (1..=barcode.len())
        .find(|&length| {
            let mut instructions = vec![None; length];

            barcode.iter().enumerate().all(|(index, &color)| {
                if color == '?' {
                    return true;
                }

                let instruction = &mut instructions[index % length];
                match instruction {
                    Some(existing) => *existing == color,
                    None => {
                        *instruction = Some(color);
                        true
                    }
                }
            })
        })
        .unwrap_or(1)
}

fn main() -> io::Result<()> {
    let contents =
        fs::read_to_string("/Users/chhayankkumar/Desktop/advent-of-code-2026/src/day04.txt")?;
    let barcode: Vec<char> = contents
        .chars()
        .filter(|&character| character != '\r' && character != '\n')
        .collect();

    println!("{}", minimum_instructions(&barcode));

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::minimum_instructions;

    #[test]
    fn finds_minimum_instructions() {
        let cases = [
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
        ];

        for (barcode, expected) in cases {
            let barcode: Vec<char> = barcode.chars().collect();
            assert_eq!(minimum_instructions(&barcode), expected);
        }
    }

    #[test]
    fn finds_minimum_instructions_for_concatenated_document() {
        let document = "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r";
        let barcode: Vec<char> = document
            .chars()
            .filter(|&character| character != '\r' && character != '\n')
            .collect();

        assert_eq!(minimum_instructions(&barcode), 16);
    }
}
