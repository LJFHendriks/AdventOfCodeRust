use std::collections::HashSet;
use itertools::Itertools;

type Input = Vec<Button>;

#[derive(Debug)]
pub enum Button {
    Append(i32),
    Multiply(i32),
    Divide(i32),
    Replace(String, String),
    Octal,
    BackSpace
}

pub fn parse(input: &str) -> Input {
    input.split_whitespace().map(parse_button).collect()
}

fn parse_button(input: &str) -> Button {
    let inner = input.trim().strip_prefix("[").and_then(|s| s.strip_suffix("]")).unwrap();
    match inner {
        "oct" => Button::Octal,
        "bksp" => Button::BackSpace,
        s if s.contains("->") => {
            let (from, to) = s.split_once("->").unwrap();
            Button::Replace(from.to_string(), to.to_string())
        },
        s if s.starts_with('*') => Button::Multiply(s[1..].parse().unwrap()),
        s if s.starts_with('/') => Button::Divide(s[1..].parse().unwrap()),
        s  => Button::Append(s.parse().unwrap())
    }
}

pub fn to_octal(mut a: i32) -> i32 {
    let mut octal = 0;
    let mut order = 1;
    while a > 0 {
        octal += (a % 8) * order;
        order *= 10;
        a /= 8;
    }
    octal

}

fn apply_button(state: i32, button: &Button) -> i32 {
    match button {
        Button::Append(a) => state * 10 + a,
        Button::Multiply(a) => state * a,
        Button::Divide(a) => state / a,
        Button::Replace(a, b) => state.to_string().replace(a, b).parse().unwrap(),
        Button::Octal => to_octal(state),
        Button::BackSpace => state / 10
    }
}

fn apply_button_safe(state: i32, button: &Button) -> i32 {
    let new_state = apply_button(state, button);
    if new_state > 9999 { state }  else { new_state }
}

fn microwave(buttons: &Input, max_presses: usize, max_display: i32) -> i32 {
    let mut reached_states = HashSet::from([0]);
    let mut new_states = vec![0];

    for _ in 0..max_presses {
        if new_states.is_empty() {
            break
        }
        new_states =  new_states
            .iter().cartesian_product(buttons)
            .map(|(&state, button)| apply_button_safe(state, button))
            .filter(|&state| state <= max_display && reached_states.insert(state))
            .collect();
    }
    reached_states.iter().sum()
}

pub fn part1(input: &Input) -> i32 {
    microwave(input, 3, i32::MAX)
}

pub fn part2(input: &Input) -> i32 {
    microwave(input, usize::MAX, 9999)
}