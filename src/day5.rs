use std::collections::HashSet;

use quest_helper::register;

#[derive(Clone, Copy)]
enum Op {
    App(u64),
    Mul(u64),
    Div(u64),
    Map(u64, u64),
    Oct,
    Del,
}

fn parse(input: &str) -> Vec<Op> {
    let input = input.trim();
    let input = input.strip_prefix('[').unwrap();
    let input = input.strip_suffix(']').unwrap();

    input
        .split("] [")
        .map(|op| {
            if let Ok(n) = op.parse() {
                Op::App(n)
            } else if let Some(n) = op.strip_prefix("*") {
                Op::Mul(n.parse().unwrap())
            } else if let Some(n) = op.strip_prefix("/") {
                Op::Div(n.parse().unwrap())
            } else if let Some((a, b)) = op.split_once("->") {
                Op::Map(a.parse().unwrap(), b.parse().unwrap())
            } else if op == "oct" {
                Op::Oct
            } else if op == "bksp" {
                Op::Del
            } else {
                unreachable!()
            }
        })
        .collect()
}

fn map(mut i: u64, a: u64, b: u64) -> u64 {
    if i == 0 && a == 0 {
        return b;
    }

    let mut p = 1;
    let mut r = 0;

    while i != 0 {
        let d = i % 10;
        i /= 10;

        let d = if d == a { b } else { d };
        r += d * p;
        p *= 10;
    }

    r
}

fn oct(mut i: u64) -> u64 {
    let mut p = 1;
    let mut r = 0;

    while i != 0 {
        let d = i % 8;
        i /= 8;

        r += d * p;
        p *= 10;
    }

    r
}

fn apply(numbers: &HashSet<u64>, ops: &[Op], out: &mut Vec<u64>) {
    for &op in ops {
        match op {
            Op::App(n) => out.extend(numbers.iter().map(|&i| 10 * i + n)),
            Op::Mul(n) => out.extend(numbers.iter().map(|&i| i * n)),
            Op::Div(n) => out.extend(numbers.iter().map(|&i| i / n)),
            Op::Map(a, b) => out.extend(numbers.iter().map(|&i| map(i, a, b))),
            Op::Oct => out.extend(numbers.iter().map(|&i| oct(i))),
            Op::Del => out.extend(numbers.iter().map(|&i| i / 10)),
        }
    }
}

#[register]
pub fn part1(input: &str) -> u64 {
    let ops = parse(input);
    let mut numbers = HashSet::from([0]);
    let mut next = Vec::new();

    for _ in 0..3 {
        apply(&numbers, &ops, &mut next);
        numbers.extend(next.drain(..));
    }

    numbers.iter().copied().sum()
}

#[register]
pub fn part2(input: &str) -> u64 {
    let ops = parse(input);
    let mut numbers = HashSet::from([0]);
    let mut next = Vec::new();

    loop {
        apply(&numbers, &ops, &mut next);

        let mut changed = false;
        for n in next.drain(..) {
            if n < 10000 && numbers.insert(n) {
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }

    numbers.iter().copied().sum()
}
