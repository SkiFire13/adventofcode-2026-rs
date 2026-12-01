use quest_helper::prelude::*;
use quest_helper::register;

fn parse_sorted(input: &str) -> impl DoubleEndedIterator<Item = u64> {
    input
        .lines()
        .map(|line| line.parse().unwrap())
        .counts()
        .into_iter()
        .map(|(n, c)| (c, n))
        .sorted()
        .map(|(_, n)| n)
}

#[register]
pub fn part1(input: &str) -> u64 {
    parse_sorted(input).rev().take(3).product()
}

#[register]
pub fn part2(input: &str) -> u64 {
    parse_sorted(input).take(3).product()
}
