use std::fs;

struct Combination {
    result: i32,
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

    println!("hello");
    0
}

fn part2(data: &str) -> i64 {
    data.lines().count() as i64
}

fn solve_combination(combination: &Combination) -> i64 {
    let mut result = 0 as i64;

    result += push_button(result, button);

    0
}

fn push_button(current: &i64, button: &str) -> i64 {}
