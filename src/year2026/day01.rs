use counter::Counter;

type Input = (i32, i32);

pub fn parse(input: &str) -> Input {
    let ordered_counts = input.lines().map(|line| {
        // Map line to correct input
        line.parse::<i32>().unwrap()
    }).collect::<Counter<_>>().most_common();
    (ordered_counts[..3].iter().map(|(n, _)| n).product(), ordered_counts[ordered_counts.len() - 3..].iter().map(|(n, _)| n).product())
}

pub fn part1(input: &Input) -> i32 {
    input.0
}

pub fn part2(input: &Input) -> i32 { input.1 }