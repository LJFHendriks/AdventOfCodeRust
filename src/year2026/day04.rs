type Input = Vec<Vec<i32>>;

pub fn parse(input: &str) -> Input {
    input
        .lines()
        .map(|line| {
            line.trim()
                .bytes()
                .map(|ch| match ch {
                    b'r' => 1,
                    b'o' => 2,
                    b'y' => 3,
                    b'g' => 4,
                    b'b' => 5,
                    b'v' => 6,
                    b'?' => 0,
                    other => panic!("unexpected input: {}", other as char),
                })
                .collect()
        })
        .collect()
}

pub fn part1(input: &Input) -> usize {
    input.iter().map(|line| find_minimum_barcode(line)).sum()
}

pub fn part2(input: &Input) -> usize {
    let long_line: Vec<i32> = input.concat();
    find_minimum_barcode(&long_line)
}

fn match_instruction(line: &[i32], mut instruction: Vec<i32>) -> bool {
    let size = instruction.len();
    for (i, &a) in line.iter().enumerate() {
        let b = instruction[i % size];
        if a != b && a != 0 {
            if b == 0 {
                instruction[i % size] = a;
                continue;
            }
            return false;
        }
    }
    true
}

fn find_minimum_barcode(barcode: &[i32]) -> usize {
    for size in 1..=barcode.len() {
        let instruction = barcode[0..size].to_vec();
        if match_instruction(barcode, instruction) {
            return size;
        }
    }
    barcode.len()
}
