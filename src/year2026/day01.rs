use std::collections::HashMap;
use itertools::Itertools;

type Input = HashMap<i32, usize>;

pub fn parse(input: &str) -> Input {
    input.lines().map(|line| {
        // Map line to correct input
        line.parse::<i32>().unwrap()
    }).counts()
}

pub fn part1(input: &Input) -> i32 {
    input.iter()
        .k_largest_by_key(3, |&(_, count)| count)
        .map(|(n, _)| n)
        .product()
}

pub fn part2(input: &Input) -> i32 {
    input.iter()
        .k_smallest_by_key(3, |&(_, count)| count)
        .map(|(n, _)| n)
        .product()
}