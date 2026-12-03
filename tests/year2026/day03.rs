use aoc::year2026::day03::*;

#[test]
fn part1_test() {
    let input = parse("#...#
.....
.....
.....
#...#");
    assert_eq!(part1(&input), 1);
    let input = parse(".#..#
.....
.....
.#..#
.....");
    assert_eq!(part1(&input), 1);
    let input = parse(".....
.....
.##..
.##..
.....");
    assert_eq!(part1(&input), 1);
    let input = parse("#.###
.##.#
##.##
.#.#.
.##.#");
    assert_eq!(part1(&input), 1);

    let input = parse("#..#
.##.
.##.
#..#");
    assert_eq!(part1(&input), 2);
    let input = parse("#...#
.....
..#.#
.....
#.#.#");
    assert_eq!(part1(&input), 2);
    let input = parse("#...#..
.......
..#...#
.......
#...#..
.......
..#...#");
    assert_eq!(part1(&input), 2);
    let input = parse(".##..
.##.#
.....
#.##.
..##.");
    assert_eq!(part1(&input), 2);


    let input = parse("#.#.#
.....
#.#.#
.....
#.#.#");
    assert_eq!(part1(&input), 5);

    let input = parse("#####
#####
#####
#####
#####");
    assert_eq!(part1(&input), 30);
}

#[test]
fn part2_test() {
    let input = parse("#...#
.....
.....
.....
#...#");
    assert_eq!(part2(&input), 1);
    let input = parse(".#...
....#
.....
#....
...#.");
    assert_eq!(part2(&input), 1);
    let input = parse("..#..
.....
#...#
.....
..#..");
    assert_eq!(part2(&input), 1);
    let input = parse("....#..
.......
#......
.......
......#
.......
..#....");
    assert_eq!(part2(&input), 1);


    let input = parse("#..#..#
.......
.......
#..#..#
.......
.......
#..#..#");
    assert_eq!(part2(&input), 6);
    let input = parse("..#....
....#..
.#....#
...#...
#....#.
..#....
....#..");
    assert_eq!(part2(&input), 6);

    let input = parse("#.###
.##.#
##.##
.#.#.
.##.#");
    assert_eq!(part2(&input), 5);

    let input = parse("#######
#######
#######
#######
#######
#######
#######");
    assert_eq!(part2(&input), 196);
}