use itertools::Itertools;

type Input = Vec<i32>;

pub fn parse(input: &str) -> Input {
    input
        .trim()
        .bytes()
        .map(|ch| match ch {
            b'r' => 6,
            b'o' => 1,
            b'y' => 2,
            b'g' => 3,
            b'b' => 4,
            b'v' => 5,
            other => panic!("unexpected input: {}", other as char),
        })
        .collect()
}

pub fn part1(input: &Input) -> i32 {
    std::iter::once(&6)
        .chain(input)
        .tuple_windows()
        .map(|(&a, &b)| distance_between(a, b))
        .sum()
}

pub fn part2(input: &Input) -> i32 {
    let mut sum = 0;
    let counts = input.iter().counts();
    let mut current = 0;

    for waypoint in (1..=6).rev() {
        if let Some(&count) = counts.get(&waypoint) {
            sum += distance_between(current, waypoint) + 6 * (count as i32 - 1);
            current = waypoint;
        }
    }
    sum
}

fn distance_between(a: i32, b: i32) -> i32 {
    (b - a - 1).rem_euclid(6) + 1
}
