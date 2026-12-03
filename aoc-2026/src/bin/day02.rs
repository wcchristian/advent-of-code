use std::fs;
use std::collections::HashMap;

fn main() {
    let example = fs::read_to_string("inputs/day02_example.txt")
        .expect("Failed to read example file");
    let input = fs::read_to_string("inputs/day02_input.txt")
        .expect("Failed to read input file");

    println!("--- Example ---");
    println!("Part 1: {}", part1(&example));
    println!("Part 2: {}", part2(&example));

    println!("--- Real Input ---");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(data: &str) -> usize {
    let map: HashMap<char, usize> = "roygbv".chars().enumerate().map(|(i, c)| (c, i)).collect();
    let navigation: String = String::from("r") + data.trim();
    let mut distances: Vec<usize> = Vec::new();

    for (curr, next) in navigation.chars().zip(navigation.chars().skip(1)) {

        // find the distance between current and next points
        if let (Some(&curr_idx), Some(&next_idx)) = (map.get(&curr), map.get(&next)) {
            if map.get(&next) > map.get(&curr) {
                distances.push(next_idx - curr_idx);
            } else if map.get(&next) == map.get(&curr) {
                distances.push(6);
            } else {
                distances.push(6 - (curr_idx - next_idx));
            }
        }
    }

    distances.iter().sum()
}

fn part2(data: &str) -> isize {
    let navigation: &str = data.trim();
    let mut distances: Vec<isize> = Vec::new();

    let mut counts: HashMap<char, isize> = HashMap::new();

    for c in navigation.chars() {
        *counts.entry(c).or_insert(0) += 1;
    }

    // resulting sum in this block will be too large since it doesn't account for moves.
    distances.push(6 * counts.get(&'r').copied().unwrap_or(0));
    distances.push(6 * counts.get(&'o').copied().unwrap_or(0));
    distances.push(6 * counts.get(&'y').copied().unwrap_or(0));
    distances.push(6 * counts.get(&'g').copied().unwrap_or(0));
    distances.push(6 * counts.get(&'b').copied().unwrap_or(0));
    distances.push(6 * counts.get(&'v').copied().unwrap_or(0));

    // penalty makes up for the above comment. bottom to top, if the only char is r then we know there is 0
    // penalty, if chars are r and v we know it moves once so the penalty is one, etc.
    let penalty = if counts.contains_key(&'o') {
        5
    } else if counts.contains_key(&'y') {
        4
    } else if counts.contains_key(&'g') {
        3
    } else if counts.contains_key(&'b') {
        2
    } else if counts.contains_key(&'v') {
        1
    } else {
        0
    };

    distances.push(-penalty);

    distances.iter().sum()
}
