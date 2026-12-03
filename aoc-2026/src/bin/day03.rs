use std::fs;

fn main() {
    let example = fs::read_to_string("inputs/day03_example.txt")
        .expect("Failed to read example file");
    let input = fs::read_to_string("inputs/day03_input.txt")
        .expect("Failed to read input file");

    println!("--- Example ---");
    println!("Part 1: {}", part1(&example));
    println!("Part 2: {}", part2(&example));

    println!("--- Real Input ---");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(data: &str) -> i64 {
    // Parse lines and solve Part 1
    data.lines().count() as i64
}

fn part2(data: &str) -> i64 {
    // Parse lines and solve Part 2
    data.lines().count() as i64
}
