use quest_helper::{prelude::Itertools, register};

fn solve_line(line: &[u8]) -> u64 {
    (1..line.len())
        .find(|&period| {
            (0..period).all(|offset| {
                line.iter()
                    .skip(offset)
                    .step_by(period)
                    .filter(|&&b| b != b'?')
                    .all_equal()
            })
        })
        .unwrap_or(line.len()) as u64
}

#[register]
pub fn part1(input: &str) -> u64 {
    input.lines().map(|line| solve_line(line.as_bytes())).sum()
}

#[register]
pub fn part2(input: &str) -> u64 {
    let line = input
        .lines()
        .map(|l| l.trim().bytes())
        .flatten()
        .collect::<Vec<_>>();

    solve_line(&line)
}
