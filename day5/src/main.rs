mod button;

use std::{
    collections::{HashSet, VecDeque},
    error::Error,
    fs::read_to_string,
};

use itertools::Itertools;

use crate::button::Button;

fn main() -> Result<(), Box<dyn Error>> {
    let buttons = read_to_string("day5/src/in.txt")?;

    let buttons = buttons
        .split_whitespace()
        .map(str::trim)
        .map(|btn| Button::parse(btn).expect(&format!("Invalid: {}", btn)))
        .collect_vec();
    
    part1(&buttons);
    part2(&buttons);
    Ok(())
}

fn part1(buttons: &[Button]) {
    let mut level: HashSet<String> = buttons
        .iter()
        .filter(|b| matches!(b, Button::Display(_) | Button::AtoB(0, _)))
        .map(|b| b.execute(String::new()))
        .collect();

    let mut all_states = level.clone();

    for _ in 1..3 {
        level = level
            .iter()
            .flat_map(|s| buttons.iter().map(move |b| b.execute(s.clone())))
            .collect();
        all_states.extend(level.iter().cloned());
    }

    let total: i32 = all_states
        .iter()
        .map(|s| s.parse::<i32>().unwrap_or(0))
        .collect::<HashSet<_>>()
        .into_iter()
        .sum();

    println!("{}", total);
}

fn part2(buttons: &[Button]) {
    let mut visited: HashSet<String> = HashSet::new();
    let mut queue: VecDeque<String> = VecDeque::new();

    visited.insert(String::new());
    queue.push_back(String::new());

    while let Some(state) = queue.pop_front() {
        for button in buttons {
            let next = button.execute(state.clone());
            if visited.insert(next.clone()) {
                queue.push_back(next);
            }
        }
    }

    let total = visited
        .iter()
        .map(|s| s.parse::<i64>().unwrap_or(0))
        .collect::<HashSet<_>>()
        .into_iter()
        .sum::<i64>();

    println!("{}", total);
}
