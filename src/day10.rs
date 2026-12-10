use std::collections::HashSet;

use quest_helper::register;

#[register]
pub fn part1(input: &str) -> u64 {
    let mut tot = 1;
    for region in input.split("\n\n") {
        let grid = region
            .lines()
            .map(|l| l.trim().as_bytes())
            .collect::<Vec<_>>();
        let (w, h) = (grid[0].len(), grid.len());

        let mut region_tot = 0;
        for y in 0..h {
            'x: for x in 0..w {
                if grid[y][x] != b'@' {
                    continue;
                }

                let mut queue = vec![(x, y)];
                let mut next = Vec::new();
                let mut d = 0;
                let mut seen = HashSet::new();
                loop {
                    for (x, y) in queue.drain(..) {
                        if seen.insert((x, y)) {
                            if grid[y][x] == b'S' {
                                region_tot += d;
                                continue 'x;
                            }

                            if grid[y - 1][x] != b'#' {
                                next.push((x, y - 1));
                            }
                            if grid[y + 1][x] != b'#' {
                                next.push((x, y + 1));
                            }
                            if grid[y][x - 1] != b'#' {
                                next.push((x - 1, y));
                            }
                            if grid[y][x + 1] != b'#' {
                                next.push((x + 1, y));
                            }
                        }
                    }

                    d += 1;
                    (queue, next) = (next, queue);
                }
            }
        }

        tot *= region_tot;
    }

    tot
}

#[register]
pub fn part2(input: &str) -> u64 {
    let mut tot = 1;
    'r: for region in input.split("\n\n") {
        let grid = region
            .lines()
            .map(|l| l.trim().as_bytes())
            .collect::<Vec<_>>();
        let (w, h) = (grid[0].len(), grid.len());

        let mut robots = Vec::new();
        for y in 0..h {
            for x in 0..w {
                if grid[y][x] == b'@' {
                    robots.push((x, y));
                }
            }
        }

        let mut queue = vec![robots];
        let mut next = Vec::new();
        let mut d = 0;
        let mut seen = HashSet::new();
        loop {
            debug_assert!(!queue.is_empty());
            for robots in queue.drain(..) {
                if seen.insert(robots.clone()) {
                    if robots.iter().all(|&(x, y)| grid[y][x] == b'S') {
                        tot *= d;
                        continue 'r;
                    }

                    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        let mut new_robots = Vec::with_capacity(robots.len());
                        for &(x, y) in &robots {
                            let (nx, ny) = (x.wrapping_add_signed(dx), y.wrapping_add_signed(dy));
                            if grid[ny][nx] != b'#' {
                                new_robots.push((nx, ny));
                            } else {
                                new_robots.push((x, y));
                            }
                        }
                        next.push(new_robots);
                    }
                }
            }

            d += 1;
            (queue, next) = (next, queue);
        }
    }

    tot
}
