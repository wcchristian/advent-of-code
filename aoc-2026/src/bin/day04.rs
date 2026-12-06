use std::fs;

fn main() {
    let example = fs::read_to_string("inputs/day04_example.txt")
        .expect("Failed to read example file");
    let input = fs::read_to_string("inputs/day04_input.txt")
        .expect("Failed to read input file");

    println!("--- Example ---");
    println!("Part 1: {}", part1(&example));
    println!("Part 2: {}", part2(&example));

    println!("--- Real Input ---");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(data: &str) -> usize {

    let lines: Vec<&str> = data.lines().collect();
    let mut lengths: Vec<usize> = Vec::new();

    // Stupid way to solve: for each line, find the pattern?

    for line in lines.iter() {
        lengths.push(get_smallest_instruction_len(line));
    }

    lengths.iter().sum()
}

fn part2(data: &str) -> usize {
    let barcode = data.replace("\n", "");
    get_smallest_instruction_len(&barcode)
}

fn get_smallest_instruction_len(line: &str) -> usize {
    for length in 1..=line.len() {
        if fits(line, length) {
            return length
        }
    }
    0
}


fn fits(code: &str, length: usize) -> bool {
    let mut slots: Vec<Option<char>> = vec![None; length];

    for (idx, color) in code.chars().enumerate() {
        if color == '?' {
            continue;
        }

        let slot = idx % length;
        match slots[slot] {
            None => slots[slot] = Some(color),           // First known color for this slot.
            Some(previous) if previous != color => return false,
            Some(_) => {}                                // Same color. Keep going.
        }
    }

    true
}
