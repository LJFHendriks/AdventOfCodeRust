use aoc::year2026::day02::*;

#[test]
fn part1_test() {
    let input = parse("obbvb");
    assert_eq!(part1(&input), 16);
    let input = parse("roygbv");
    assert_eq!(part1(&input), 11);
    let input = parse("vbgyor");
    assert_eq!(part1(&input), 30);
    let input = parse("vvvvvv");
    assert_eq!(part1(&input), 35);
}

#[test]
fn part2_test() {
    let input = parse("rybryb");
    assert_eq!(part2(&input), 32);
    let input = parse("vrvbvg");
    assert_eq!(part2(&input), 33);
    let input = parse("groovyyoyo");
    assert_eq!(part2(&input), 55);
    let input = parse("roygbvroygbvroygbv");
    assert_eq!(part2(&input), 103);
}