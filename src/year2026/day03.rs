type Input = Vec<Vec<bool>>;

pub fn parse(input: &str) -> Input {
    input.lines().map(|line| {
        line
            .trim()
            .bytes()
            .map(|ch| match ch {
                b'#' => true,
                b'.' => false,
                other => panic!("unexpected input: {}", other as char),
            })
            .collect()
    }).collect()
}

pub fn part1(input: &Input) -> i32 {
    count_squares(input, false)
}

pub fn part2(input: &Input) -> i32 {
    count_squares(input, true)
}

fn count_squares(grid: &Input, tilted: bool) -> i32 {
    let mut sum = 0;
    let shortest_side = grid.len().min(grid[0].len());

    for (i, row) in grid.iter().enumerate() {
        for (j, &value) in row.iter().enumerate() {
            if !value {
                continue;
            }
            for size in 1..shortest_side {
                let max_tilt = if tilted { (shortest_side-size - 1).min(j) } else { 0 };
                for tilt in 0..=max_tilt {
                    if is_set(grid, i + size, j - tilt)
                        && is_set(grid, i + tilt, j + size)
                        && is_set(grid, i + size + tilt, j + size - tilt) {
                        sum += 1;
                    }
                }
            }
        }
    }
    sum
}

fn is_set(grid: &Input, i: usize, j: usize) -> bool {
    grid.get(i).and_then(|row| row.get(j)) == Some(&true)
}