use std::fs;
use std::io;

fn find_num_of_squares(grid: Vec<Vec<char>>) -> usize {
    let rows = grid.len();
    let Some(first_row) = grid.first() else {
        return 0;
    };
    let cols = first_row.len();
    if cols == 0 {
        return 0;
    }

    let mut count = 0;
    for row in 0..rows {
        for col in 0..cols {
            if grid[row][col] != '#' {
                continue;
            }

            let max_side = (rows - 1 - row).min(cols - 1 - col);
            for side in 1..=max_side {
                let max_offset = (rows - 1 - row - side).min(col);
                for offset in 0..=max_offset {
                    if grid[row + offset][col + side] == '#'
                        && grid[row + side][col - offset] == '#'
                        && grid[row + side + offset][col + side - offset] == '#'
                    {
                        count += 1;
                    }
                }
            }
        }
    }
    count
}
fn main() -> io::Result<()> {
    let contents =
        fs::read_to_string("/Users/chhayankkumar/Desktop/advent-of-code-2026/src/graph.txt")?;
    let grid: Vec<Vec<char>> = contents
        .lines()
        .map(|line| line.trim_end_matches('\r').chars().collect())
        .collect();

    println!("File contents:\n{:?}", grid);
    let res = find_num_of_squares(grid);
    println!("Number of squares: {}", res);
    Ok(())
}
