use std::{collections::VecDeque, error::Error, fs::read_to_string};

const WAYPOINTS: &str = "roygbv";

fn main() -> Result<(), Box<dyn Error>> {
    let program = read_to_string("day2/src/in.txt")?;

    part1(&program);

    part2(&program);

    Ok(())
}

fn part1(program: &str) {
    let mut path = 0;

    let mut current_idx = 0usize;

    for entry in program.chars() {
        let target_idx = WAYPOINTS.find(entry).unwrap();

        path += calculate_distance(current_idx, target_idx);

        current_idx = target_idx;
    }

    println!("Part 1 {}", path);
}

fn part2(program: &str) {
    let mut char_deq = program.chars().collect::<VecDeque<_>>();

    let mut current_idx = 0usize;

    let mut path = 0;

    while !char_deq.is_empty() {
        let cloned = char_deq.clone();

        let mut target_idx_max = 0;
        let mut distance_max = 0;
        let mut entry_idx = 0;

        for (idx, entry) in cloned.iter().enumerate() {
            let target_idx = WAYPOINTS.find(*entry).unwrap();

            let distance = calculate_distance(current_idx, target_idx);

            if distance > distance_max {
                target_idx_max = target_idx;
                distance_max = distance;
                entry_idx = idx;
            }
        }

        char_deq.remove(entry_idx);

        path += distance_max;
        current_idx = target_idx_max;
    }

    println!("Part 2 {}", path);
}

fn calculate_distance(current_idx: usize, target_idx: usize) -> usize {
    if target_idx == current_idx {
        6
    } else if target_idx > current_idx {
        target_idx - current_idx
    } else {
        6 - (current_idx - target_idx)
    }
}
