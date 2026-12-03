use std::fs;
use std::io;

fn find_num_of_squares(grid: Vec<Vec<char>>) -> usize {
    // dp[i][j] = number of squares with bottom-right corner at (i, j)
    // dp[i][j] => i,j should be #, check all possible squares with bottom-right corner at (i, j)
    // k is length of square
    // dp[i-k][j-k], dp[i-k][j], dp[i][j-k] should be #, then we can form a square of length k
    let m = grid.len();
    let n = grid[0].len();
    let mut dp = vec![vec![0; n]; m];

    for i in 0..m {
        for j in 0..n {
            let mx_len = std::cmp::min(i, j);
            for k in 1..=mx_len {
                if grid[i][j] == '#'
                    && grid[i - k][j] == '#'
                    && grid[i][j - k] == '#'
                    && grid[i - k][j - k] == '#'
                {
                    dp[i][j] += 1;
                }
            }
        }
    }
    let mut res = 0;
    for i in 0..m {
        for j in 0..n {
            res += dp[i][j];
        }
    }
    res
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
