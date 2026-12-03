use std::io::Read;

fn main() {
    let mut input: String = String::new();
    std::fs::File::open("input.txt")
        .unwrap()
        .read_to_string(&mut input)
        .unwrap();
    let grid: Vec<Vec<char>> = input
        .trim()
        .lines()
        .map(|l| l.trim().chars().collect())
        .collect();
    let mut count = 0;
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            for i in 1..(grid.len() - y).min(grid[0].len() - x) {
                if grid[y][x] == '#'
                    && grid[y + i][x] == '#'
                    && grid[y][x + i] == '#'
                    && grid[y + i][x + i] == '#'
                {
                    count += 1;
                }
            }
        }
    }
    println!("{count}");
    let mut count = 0;
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            for j in 0..=y {
                for i in x + 1..(grid[0].len() - (y - j)).min(grid.len() - y + x) {
                    if grid[y][x] == '#'
                        && grid[j][i] == '#'
                        && grid[j + (i - x)][i + (y - j)] == '#'
                        && grid[y + (i - x)][x + (y - j)] == '#'
                    {
                        count += 1;
                    }
                }
            }
        }
    }
    println!("{count}");
}
