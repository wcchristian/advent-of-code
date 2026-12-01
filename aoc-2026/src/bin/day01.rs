use std::fs;
use std::collections::HashMap;
use std::cmp::Reverse;

fn main() {
    let example = fs::read_to_string("inputs/day01_example.txt")
        .expect("Failed to read example file");
    let input = fs::read_to_string("inputs/day01_input.txt")
        .expect("Failed to read input file");

    println!("--- Example ---");
    println!("Part 1: {}", part1(&example));
    println!("Part 2: {}", part2(&example));

    println!("--- Real Input ---");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}


fn part1(data: &str) -> i64 {
    let counts = get_count_map(data);

    let mut sorted: Vec<(i64, usize)> = counts.into_iter().collect();

    // sort largest to smallest
    sorted.sort_by_key(|&(_, count)| Reverse(count));

    //get the first 3 and multiply them
    sorted
        .iter()
        .take(3)
        .map(|(num, _count)| num)
        .product()
}

fn part2(data: &str) -> i64 {
    let counts = get_count_map(data);

    let mut sorted: Vec<(i64, usize)> = counts.into_iter().collect();

    // sort smallest to largest
    sorted.sort_by_key(|&(_, count)| count);

    //get the first 3 and multiply them
    sorted
        .iter()
        .take(3)
        .map(|(num, _count)| num)
        .product()
}

fn get_count_map(data: &str) -> HashMap<i64, usize> {
    let mut counts: HashMap<i64, usize> = HashMap::new();

    for line in data.lines() {
        // Parse each line into an i64, skipping any empty lines
        if let Ok(num) = line.trim().parse::<i64>() {
            *counts.entry(num).or_insert(0) += 1;
        }
    }

    counts
}
