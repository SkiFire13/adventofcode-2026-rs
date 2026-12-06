use std::collections::{HashMap, HashSet};

use quest_helper::register;

#[register]
pub fn part1(input: &str) -> u64 {
    let mut conns = HashMap::new();
    for line in input.lines() {
        let (src, dsts) = line.split_once('-').unwrap();
        let dsts = dsts.split(',');
        conns
            .entry(src)
            .or_insert_with(Vec::new)
            .extend(dsts.clone());
        for dst in dsts {
            conns.entry(dst).or_insert_with(Vec::new).push(src);
        }
    }

    let nodes = conns.len();
    let side = nodes.isqrt();
    assert_eq!(side % 2, 1);

    let center_dist = side - 1;

    let (&tl, _) = conns.iter().find(|(_, dsts)| dsts.len() == 2).unwrap();

    let mut queue = vec![tl];
    let mut next = Vec::new();
    let mut seen = HashSet::new();
    let mut ways = HashMap::from([(tl, 1u64)]);
    for _ in 0..center_dist {
        for n in queue.drain(..) {
            seen.insert(n);
            let w = ways[&n];
            for &m in &conns[n] {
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
        .map(|n| n.parse::<u64>().unwrap())
        .unwrap()
}

#[register]
pub fn part2(input: &str) -> String {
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

    let nodes = conns.len();
    let side = nodes.isqrt() - 1;
    assert_eq!(side % 2, 0);

    let corner_dists = |corner: u16| {
        let mut queue = vec![corner];
        let mut next = Vec::new();
        let mut dists = HashMap::new();

        for d in 0usize.. {
            if queue.is_empty() {
                break;
            }
            for n in queue.drain(..) {
                let prev = dists.insert(n, d);
                if prev.is_none() {
                    for &m in &conns[&n] {
                        if !dists.contains_key(&m) {
                            next.push(m);
                        }
                    }
                }
            }
            (queue, next) = (next, queue);
        }

        dists
    };

    let dists = conns
        .iter()
        .filter(|(_, dsts)| dsts.len() == 2)
        .map(|(&corner, _)| corner_dists(corner))
        .collect::<Vec<_>>();

    const FIXED: [(u16, usize, usize); 3] = [(1, 47, 30), (2, 29, 59), (3, 56, 35)];
    // const FIXED: [(u16, usize, usize); 3] = [(1, 11, 20), (2, 10, 22), (3, 12, 20)];

    for c1 in 0..4 {
        for c2 in (0..4).filter(|&c2| c1 != c2) {
            'c3: for c3 in (0..4).filter(|c3| ![c1, c2].contains(c3)) {
                let c4 = (0 + 1 + 2 + 3) - (c1 + c2 + c3);

                let ec = FIXED.map(|(p, _, _)| {
                    let [d1, d2, d3, d4] = [c1, c2, c3, c4].map(|c| dists[c][&p]);

                    let ax = ((d1 + d3) - side) / 2;
                    let ay = ((d1 + d2) - side) / 2;

                    let ax2 = side - ((d2 + d4) - side) / 2;
                    let ay2 = side - ((d3 + d4) - side) / 2;

                    assert_eq!(ax, ax2);
                    assert_eq!(ay, ay2);

                    (ax, ay)
                });

                for (i, &(_, gxi, gyi)) in FIXED.iter().enumerate() {
                    for (j, &(_, gxj, gyj)) in FIXED.iter().enumerate().skip(i + 1) {
                        let (axi, ayi) = ec[i];
                        let (axj, ayj) = ec[j];

                        if axi.wrapping_sub(axj) != gxi.wrapping_sub(gxj)
                            || ayi.wrapping_sub(ayj) != gyi.wrapping_sub(gyj)
                        {
                            continue 'c3;
                        }
                    }
                }

                let (_, gx, gy) = FIXED[0];
                let (ax, ay) = ec[0];
                let (ox, oy) = (gx - ax, gy - ay);

                let [d1, d2, d3, _] = [c1, c2, c3, c4].map(|c| dists[c][&2026]);

                let x = ox + ((d1 + d3) - side) / 2;
                let y = oy + ((d1 + d2) - side) / 2;
                return format!("{x},{y}");
            }
        }
    }

    unreachable!()
}
