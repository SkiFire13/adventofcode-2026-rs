use quest_helper::register;

fn parse(input: &str) -> impl Iterator<Item = (i64, i64, i64, i64, i64)> {
    input.lines().map(|line| {
        let line = line.strip_prefix("acc = ").unwrap();

        let (line, lt, mid) = if let Some((line, cond)) = line.split_once(" if acc ") {
            let (op, mid) = cond.split_once(' ').unwrap();
            (line, op == "<", mid.parse().unwrap())
        } else {
            (line, true, i64::MAX)
        };

        let (fac, add) = if let Some(line) = line.strip_prefix("acc + ") {
            (1, line.parse().unwrap())
        } else {
            (-1, line.strip_suffix(" - acc").unwrap().parse().unwrap())
        };

        if lt {
            (fac, add, mid, 1, 0)
        } else {
            (1, 0, mid + 1, fac, add)
        }
    })
}

#[register]
pub fn part1(input: &str) -> u64 {
    let mut n = 2026;
    for (fl, al, mid, fg, ag) in parse(input) {
        n = if n < mid { n * fl + al } else { n * fg + ag };
    }
    n as u64
}

#[register]
pub fn part2(input: &str) -> u64 {
    let mut ranges = vec![(-1 << 50, 1), (1 << 50, -1)];

    for (fl, al, mid, fg, ag) in parse(input) {
        let si = 0;
        let mut ei = ranges.len();
        let mut mi = ranges
            .iter()
            .position(|&(n, _)| n >= mid)
            .unwrap_or(ranges.len());

        if mi != ei {
            let sum = ranges[si..mi].iter().map(|&(_, d)| d).sum::<i64>();
            ranges.push(ranges[mi]);
            ranges.push((mid - 1, sum));
            ranges[mi] = (mid - 1, -sum);
            mi += 1;
            ei += 2;
        }

        for (range, f, a) in [(si..mi, fl, al), (mi..ei, fg, ag)] {
            for (n, d) in &mut ranges[range] {
                *n = *n * f + a - if f < 0 { 1 } else { 0 };
                *d *= f;
            }
        }

        ranges.sort_unstable();
    }

    ranges
        .iter()
        .take_while(|&&(n, _)| n < 2026)
        .map(|&(_, d)| d)
        .sum::<i64>() as u64
}
