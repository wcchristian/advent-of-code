use std::{collections::HashSet, fs};
use regex::Regex;

struct Combination {
    result: i64,
    operation1: String,
    operation2: String,
    operation3: String,
}

fn main() {
    let example =
        fs::read_to_string("inputs/day05_example.txt").expect("Failed to read example file");
    let input = fs::read_to_string("inputs/day05_input.txt").expect("Failed to read input file");

    println!("--- Example ---");
    println!("Part 1: {}", part1(&example));
    println!("Part 2: {}", part2(&example));

    println!("--- Real Input ---");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(data: &str) -> i64 {
    let mut combinations: Vec<Combination> = Vec::new();
    let buttons: Vec<&str> = data.trim().split(' ').collect();

    for b1 in buttons.iter() {
        for b2 in buttons.iter() {
            for b3 in buttons.iter() {
                combinations.push(Combination {
                    result: 0,
                    operation1: b1.to_string(),
                    operation2: b2.to_string(),
                    operation3: b3.to_string(),
                });
            }
        }
    }

    for combination in combinations.iter_mut() {
        combination.result = solve_combination(combination);
    }

    combinations.iter().map(|m| m.result).collect::<HashSet<i64>>().iter().sum()
}

fn part2(data: &str) -> i64 {
    let buttons: Vec<&str> = data.split_whitespace().collect();

    let mut display_states: Vec<i64> = vec![0];
    let mut visited: HashSet<i64> = HashSet::from([0]);

    while !display_states.is_empty() {
        let mut new_states: Vec<i64> = Vec::new();

        for state in &display_states {
            for button in &buttons {
                let new_state = push_button(&state.to_string(), button)
                    .parse::<i64>()
                    .unwrap();

                if new_state < 10_000
                    && visited.insert(new_state)
                {
                    new_states.push(new_state);
                }
            }
        }

        display_states = new_states;
    }

    visited.iter().sum()
}

fn solve_combination(combination: &Combination) -> i64 {
    let mut result = String::from("0");

    result = push_button(&result, &combination.operation1);
    result = push_button(&result, &combination.operation2);
    result = push_button(&result, &combination.operation3);

    result.parse::<i64>().unwrap()
}

fn push_button(current: &str, button: &str) -> String {
    let mut result = current.to_owned();

    // number button
    let mut re = Regex::new(r"\[([0-9]+)\]").unwrap();

    if re.is_match(button) {
        result.push_str(&button.replace("[", "").replace("]", ""));
        return result;
    }

    // mult
    re = Regex::new(r"\[\*([0-9]+)\]").unwrap();

    if re.is_match(button) {
        let cleaned = button.replace(['[', ']', '*'], "");
        return (current.parse::<i32>().unwrap() * cleaned.parse::<i32>().unwrap()).to_string();
    }

    // division
    re = Regex::new(r"\[\/([0-9]+)\]").unwrap();

    if re.is_match(button) {
        let cleaned = button.replace(['[', ']', '/'], "");
        return (current.parse::<i32>().unwrap() / cleaned.parse::<i32>().unwrap()).to_string();
    }

    // replace
    re = Regex::new(r"^\[([0-9]+)->([0-9]+)\]$").unwrap();

    if re.is_match(button) {
        let cleaned = button.replace(['[', ']'], "");
        let split: Vec<&str> = cleaned.split("->").collect();
        return current.replace(split[0], split[1]);
    }

    // octal
    re = Regex::new(r"\[oct\]").unwrap();

    if re.is_match(button) {
        let num = current.parse::<i32>().unwrap();
        return format!("{num:o}")
    }

    // backspace
    re = Regex::new(r"\[bksp\]").unwrap();

    if re.is_match(button) {
        result.pop();
        if result.is_empty() {
            result.push('0');
        }
        return result
    }

    result
}
