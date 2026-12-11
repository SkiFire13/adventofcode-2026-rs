use std::num::Saturating;

use quest_helper::register;

struct Instruction {
    fac: i64,
    add: i64,
    cond: Option<(bool, i64)>,
}

fn parse(input: &str) -> impl Iterator<Item = Instruction> {
    input.lines().map(|line| {
        let line = line.strip_prefix("acc = ").unwrap();
        if let Some(line) = line.strip_prefix("acc + ") {
            let (n, rest) = line.split_once(" if acc ").unwrap_or((line, ""));
            let n = n.parse().unwrap();
            let cond = rest
                .split_once(' ')
                .map(|(op, m)| (op == "<", m.parse().unwrap()));
            Instruction {
                fac: 1,
                add: n,
                cond,
            }
        } else {
            let (n, rest) = line.split_once(" - acc").unwrap();
            let n = n.parse().unwrap();

            let cond = rest.strip_prefix(" if acc ").and_then(|rest| {
                rest.split_once(' ')
                    .map(|(op, m)| (op == "<", m.parse().unwrap()))
            });
            Instruction {
                fac: -1,
                add: n,
                cond,
            }
        }
    })
}

#[register]
pub fn part1(input: &str) -> u64 {
    let mut n = 2026;
    for instr in parse(input) {
        if let Some((op, rhs)) = instr.cond {
            let run = match op {
                true => n < rhs,
                false => n > rhs,
            };

            if !run {
                continue;
            }
        }

        n = instr.fac * n + instr.add;
    }
    n as u64
}

#[register]
pub fn part2(input: &str) -> u64 {
    fn simplify_ranges(ranges: &mut Vec<(Saturating<i64>, Saturating<i64>, usize)>) {
        ranges.retain(|(s, e, _)| s <= e);
        ranges.sort_unstable();

        let mut i = 0;
        let mut j = 0;

        let len = ranges.len();

        'i: while j < len {
            let (mut si, mut ei, mut ni) = ranges[j];
            j += 1;

            while j < len && ranges[j].0 <= ei {
                let (sj, ej, nj) = ranges[j];
                j += 1;

                if si != sj {
                    ranges.push((si, sj - Saturating(1), ni));
                }
                ranges.push((sj, ei.min(ej), ni + nj));
                if ei == ej {
                    continue 'i;
                }

                (si, ei, ni) = if ei > ej {
                    (ej + Saturating(1), ei, ni)
                } else {
                    (ei + Saturating(1), ej, nj)
                };
            }

            ranges[i] = (si, ei, ni);
            i += 1;
        }

        ranges.drain(i..len);
        ranges.retain(|(s, e, _)| s <= e);
        ranges.sort_unstable();

        let mut i = 0;
        let mut j = 0;

        let len = ranges.len();

        while j < len {
            let (_, mut ei, ni) = ranges[j];
            j += 1;

            while j < len && ranges[j].0 == ei + Saturating(1) && ranges[j].2 == ni {
                ei = ranges[j].1;
                j += 1;
            }

            ranges[i].1 = ei;
            i += 1;
        }

        ranges.truncate(i);
    }

    let mut ranges = vec![(Saturating(i64::MIN), Saturating(i64::MAX), 1)];

    for instr in parse(input) {
        for i in 0..ranges.len() {
            let (s, e, n) = ranges[i];

            let (mut sx, mut ex) = (s, e);
            if let Some((op, rhs)) = instr.cond {
                if op {
                    // if n < rhs => n is max rhs-1
                    ex = e.min(Saturating(rhs) - Saturating(1));
                    ranges.push((s.max(Saturating(rhs)), e, n));
                } else {
                    // if n > rhs => n is min rhs + 1
                    sx = s.max(Saturating(rhs) + Saturating(1));
                    ranges.push((s, e.min(Saturating(rhs)), n));
                }
            }

            if sx <= ex {
                let a = sx * Saturating(instr.fac) + Saturating(instr.add);
                let b = ex * Saturating(instr.fac) + Saturating(instr.add);
                ranges[i] = (a.min(b), a.max(b), n);
            } else {
                ranges[i] = (Saturating(1), Saturating(0), 0);
            }
        }

        simplify_ranges(&mut ranges);
    }

    ranges
        .iter()
        .filter(|&&(s, e, _)| s.0 <= 2026 && 2026 <= e.0)
        .map(|&(_, _, n)| n as u64)
        .sum()
}
