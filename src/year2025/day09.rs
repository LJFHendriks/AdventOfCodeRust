use crate::util::point::Point;
use itertools::Itertools;

type Input = Vec<Point<i32>>;

pub fn parse(input: &str) -> Input {
    input.lines().map(|line| {
        // Map line to correct input
        let parsed_line: Vec<_> = line.split(",").map(
            |value| value.parse().unwrap()
        ).collect();
        Point::new(parsed_line[0], parsed_line[1])
    }).collect()
}

pub fn part1(input: &Input) -> i64 {
    let mut max = 0;
    for point_a in input {
        for point_b in input {
            let area = area(point_a, point_b);
            if area > max {
                max = area;
            }
        }
    }
    max
}

pub fn part2(input: &Input) -> i64 {
    // Implement part 2
    let mut max_1 = 0;
    let mut old_point = &input[input.len()-2];

    for (a, b, c) in input.iter().circular_tuple_windows() {
        if (a.x == b.x) {
            if (b.y != c.y) {
                panic!("Not as expected")
            }
        }
        else if (a.y == b.y) {
            if (b.x != c.x) {
                panic!("Not as expected")
            }
        }
        else {
            panic!("Not as expected")
        }
    }


    for point in input.iter().step_by(2) {
        let area = area(point, old_point);
        if area> max_1 {
            max_1 = area;
        }
        old_point = point;
    }

    let mut max_2 = 0;
    old_point = &input[input.len()-1];
    for point in input.iter().skip(1).step_by(2) {
        let area = area(point, old_point);
        if area> max_2 {
            max_2 = area;
        }
        old_point = point;
    }
    dbg!(max_1);
    dbg!(max_2);
    max_1
}

fn area(point_a: &Point<i32>, point_b: &Point<i32>) -> i64 {
    ((point_a.x as i64 - point_b.x as i64).abs() + 1) * ((point_a.y as i64 - point_b.y as i64).abs() + 1)
}