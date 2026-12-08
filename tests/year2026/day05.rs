use aoc::year2026::day05::*;

const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

#[test]
fn part1_test() {
    let input = parse(EXAMPLE);
    assert_eq!(part1(&input), 4268);
}

#[test]
fn part2_test() {
    let input = parse(EXAMPLE);
    assert_eq!(part2(&input), 35332647);
}

#[test]
fn to_octal_test() {
    assert_eq!(to_octal(123), 173);
    assert_eq!(to_octal(173), 255);
    assert_eq!(to_octal(125), 175);
    assert_eq!(to_octal(900), 1604);
    assert_eq!(to_octal(8), 10);
}