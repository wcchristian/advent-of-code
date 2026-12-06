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
    let grid: Vec<Vec<char>> = data
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    let mut square_count = 0;
    for (y, row) in grid.iter().enumerate() {
        for (x, &cell) in row.iter().enumerate() {
            if grid[y][x] == '#' {
                square_count += count_squares(&x, &y, &grid);
            }
        }
    }

    square_count
}

fn part2(data: &str) -> i64 {
    let grid: Vec<Vec<char>> = data
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    let mut square_count = 0;
    for (y, row) in grid.iter().enumerate() {
        for (x, &cell) in row.iter().enumerate() {
            if grid[y][x] == '#' {
                square_count += count_rotated_squares(&x, &y, &grid);
            }
        }
    }

    square_count
}

fn count_squares(x: &usize, y: &usize, grid: &Vec<Vec<char>>) -> i64 {
    let mut step = x + 1;
    let mut square_count = 0;
    let max_grid_index = grid[0].len() - 1;

    while step <= grid[0].len() - 1 {
        if grid[*y][step] == '#' {
            let distance  = step - x;

            if distance + *y <= max_grid_index
                && distance + *x <= max_grid_index
                && grid[*y + distance][*x + distance] == '#'
                && grid[*y + distance][*x] == '#' {
                square_count += 1;
            }
        }
        step += 1;
    }

    square_count
}

fn count_rotated_squares(x: &usize, y: &usize, grid: &Vec<Vec<char>>) -> usize {
    let mut square_count = 0;

    for (y1, row) in grid.iter().enumerate().skip(*y) {
        for (x1, &cell) in row.iter().enumerate().skip(*x + 1) { // +1 here so we don't check the origin coords
            if cell != '#' { //it's not a tree, move on
                continue;
            }

            // distance between where we are and initial tree
            let dx = x1 - *x;
            let dy = y1 - *y;

            // Corner 1 → 2: move by (-dy, dx).
            let Some(x2) = x1.checked_sub(dy) else {
                continue;
            };
            let y2 = y1 + dx;

            // Corner 2 → 3: move by (-dx, -dy).
            let Some(x3) = x2.checked_sub(dx) else {
                continue;
            };
            let y3 = y2 - dy;

            if y2 < grid.len()
                && y3 < grid.len()
                && x2 < grid[0].len()
                && x3 < grid[0].len()
                && grid[y2][x2] == '#'
                && grid[y3][x3] == '#' {
                square_count += 1;
            }
        }
    }

    square_count
}
