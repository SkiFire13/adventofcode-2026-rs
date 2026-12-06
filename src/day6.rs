use quest_helper::register;
use std::collections::{HashMap, HashSet};

fn parse(input: &str) -> HashMap<u16, Vec<u16>> {
    let mut conns = HashMap::new();
    for line in input.lines() {
        let (src, dsts) = line.split_once('-').unwrap();
        let src = src.parse::<u16>().unwrap();
        let dsts = dsts.split(',').map(|dst| dst.parse::<u16>().unwrap());
        conns
            .entry(src)
            .or_insert_with(Vec::new)
            .extend(dsts.clone());
        for dst in dsts {
            conns.entry(dst).or_insert_with(Vec::new).push(src);
        }
    }
    conns
}

#[register]
pub fn part1(input: &str) -> u64 {
    let graph = parse(input);
    let side = graph.len().isqrt() - 1;
    assert_eq!(side % 2, 0);

    let (&tl, _) = graph.iter().find(|(_, dsts)| dsts.len() == 2).unwrap();

    let mut queue = vec![tl];
    let mut next = Vec::new();
    let mut seen = HashSet::new();
    let mut ways = HashMap::from([(tl, 1u64)]);
    for _ in 0..side {
        for n in queue.drain(..) {
            seen.insert(n);
            let w = ways[&n];
            for &m in &graph[&n] {
                if !seen.contains(&m) {
                    let s = ways.entry(m).or_insert(0);
                    if *s == 0 {
                        next.push(m);
                    }
                    *s += w;
                }
            }
        }
        (queue, next) = (next, queue);
    }

    ways.iter()
        .max_by_key(|&(_, &w)| w)
        .map(|(&n, _)| n)
        .map(|n| n as u64)
        .unwrap()
}

#[register]
pub fn part2(input: &str) -> String {
    let graph = parse(input);
    let len = graph.len().isqrt();

    let (&corner, _) = graph.iter().find(|(_, dsts)| dsts.len() == 2).unwrap();

    let mut grid = vec![u16::MAX; len * len];
    let mut node_to_grid = HashMap::new();

    let mut curr = corner;
    for x in 0..len {
        grid[len * 0 + x] = curr;
        node_to_grid.insert(curr, (x, 0));

        curr = *graph[&curr]
            .iter()
            .find(|&&next| graph[&next].len() < 4 && !node_to_grid.contains_key(&next))
            .unwrap();
    }
    for y in 1..len {
        for x in 0..len {
            let &node = graph[&grid[len * (y - 1) + x]]
                .iter()
                .find(|&next| !node_to_grid.contains_key(next))
                .unwrap();

            grid[len * y + x] = node;
            node_to_grid.insert(node, (x, y));
        }
    }

    const FIXED: [(u16, usize, usize); 3] = [(1, 47, 30), (2, 29, 59), (3, 56, 35)];
    let fixed_coords = FIXED.map(|(n, _, _)| node_to_grid[&n]);

    for flipx in 0..2 {
        let map = |(x, y)| {
            if flipx == 0 { (len - 1 - x, y) } else { (x, y) }
        };
        for flipy in 0..2 {
            let map = |(x, y)| {
                let (x, y) = map((x, y));
                if flipy == 0 { (x, len - 1 - y) } else { (x, y) }
            };
            's: for swap in 0..2 {
                let map = |(x, y)| {
                    let (x, y) = map((x, y));
                    if swap == 0 { (y, x) } else { (x, y) }
                };

                let (_, rx1, ry1) = FIXED[0];
                let (fx1, fy1) = map(fixed_coords[0]);

                let ox = rx1.wrapping_sub(fx1);
                let oy = ry1.wrapping_sub(fy1);

                for (i, &(_, rx, ry)) in FIXED.iter().enumerate().skip(1) {
                    let (fx, fy) = map(fixed_coords[i]);
                    let (ex, ey) = (fx.wrapping_add(ox), fy.wrapping_add(oy));
                    if ex != rx || ey != ry {
                        continue 's;
                    }
                }

                let (sx, sy) = map(node_to_grid[&2026]);
                let (sx, sy) = (sx.wrapping_add(ox), sy.wrapping_add(oy));
                return format!("{sx},{sy}");
            }
        }
    }

    unreachable!()
}
