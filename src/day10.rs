use std::collections::{HashMap, HashSet, hash_map::Entry};

use quest_helper::register;

fn parse(input: &str) -> impl Iterator<Item = Vec<&[u8]>> {
    input
        .split("\n\n")
        .map(|region| region.lines().map(|l| l.trim().as_bytes()).collect())
}

fn solve_single(grid: &[&[u8]]) -> (Box<[(usize, usize)]>, HashMap<(usize, usize), usize>) {
    let mut robots = Vec::new();
    let mut queue = Vec::new();
    let mut next = Vec::new();
    let mut distances = HashMap::new();

    let (w, h) = (grid[0].len(), grid.len());

    for y in 0..h {
        for x in 0..w {
            if grid[y][x] == b'@' {
                robots.push((x, y));
                continue;
            }

            if grid[y][x] != b'S' {
                continue;
            }

            queue.push((x, y));
            let mut d = 0;
            while !queue.is_empty() {
                for (x, y) in queue.drain(..) {
                    match distances.entry((x, y)) {
                        Entry::Occupied(_) => continue,
                        Entry::Vacant(entry) => _ = entry.insert(d),
                    }

                    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        let (nx, ny) = (x.wrapping_add_signed(dx), y.wrapping_add_signed(dy));
                        if grid[ny][nx] != b'#' {
                            next.push((nx, ny));
                        }
                    }
                }

                d += 1;
                (queue, next) = (next, queue);
            }
        }
    }

    (robots.into_boxed_slice(), distances)
}

#[register]
pub fn part1(input: &str) -> u64 {
    parse(input)
        .map(|grid| {
            let (robots, distances) = solve_single(&grid);
            robots.iter().map(|p| distances[p]).sum::<usize>() as u64
        })
        .product()
}

#[register]
pub fn part2(input: &str) -> u64 {
    parse(input)
        .map(|grid| {
            let (robots, distances) = solve_single(&grid);

            let mut min_d = robots.iter().map(|p| distances[p]).max().unwrap();
            let mut queues = Vec::new();
            let mut seen = HashSet::new();
            queues.resize_with(min_d + 1, Vec::new);
            queues[min_d].push((0, robots));

            loop {
                while let Some((d, robots)) = queues[min_d].pop() {
                    if robots.iter().all(|&(x, y)| grid[y][x] == b'S') {
                        return d as u64;
                    }

                    if !seen.insert(robots.clone()) {
                        continue;
                    }

                    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        let new_robots = robots
                            .iter()
                            .map(|&(x, y)| {
                                let (nx, ny) =
                                    (x.wrapping_add_signed(dx), y.wrapping_add_signed(dy));
                                if grid[ny][nx] != b'#' {
                                    (nx, ny)
                                } else {
                                    (x, y)
                                }
                            })
                            .collect::<Box<_>>();

                        let bucket =
                            (d + 1) + new_robots.iter().map(|p| distances[p]).max().unwrap();

                        if queues.len() <= bucket {
                            queues.resize_with(bucket + 1, Vec::new);
                        }
                        queues[bucket].push((d + 1, new_robots));
                    }
                }

                while queues[min_d].is_empty() {
                    min_d += 1;
                }
            }
        })
        .product()
}
