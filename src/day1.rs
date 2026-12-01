use std::collections::HashMap;

use quest_helper::register;

#[register]
pub fn part1(input: &str) -> u64 {
    let mut ids = Vec::new();
    for line in input.lines() {
        ids.push(line.parse::<u64>().unwrap());
    }

    let mut counts = HashMap::new();
    for i in ids {
        *counts.entry(i).or_insert(0) += 1;
    }
    let mut counts = counts.into_iter().map(|(i, c)| (c, i)).collect::<Vec<_>>();
    counts.sort_unstable();

    let len = counts.len();

    counts[len - 1].1 * counts[len - 2].1 * counts[len - 3].1
}

#[register]
pub fn part2(input: &str) -> u64 {
    let mut ids = Vec::new();
    for line in input.lines() {
        ids.push(line.parse::<u64>().unwrap());
    }

    let mut counts = HashMap::new();
    for i in ids {
        *counts.entry(i).or_insert(0) += 1;
    }
    let mut counts = counts.into_iter().map(|(i, c)| (c, i)).collect::<Vec<_>>();
    counts.sort_unstable();

    counts[0].1 * counts[1].1 * counts[2].1
}
