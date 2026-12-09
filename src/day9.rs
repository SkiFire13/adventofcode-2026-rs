use quest_helper::register;

#[register]
pub fn part1(input: &str) -> u64 {
    let mut grid = input
        .lines()
        .map(|l| l.trim().as_bytes().to_vec())
        .collect::<Vec<_>>();

    let (w, h) = (grid[0].len(), grid.len());

    loop {
        let mut found = false;

        for y in 0..h {
            for x in 0..w {
                if grid[y][x] != b'.' {
                    continue;
                }

                let top = y != 0 && [b'F', b'7', b'|'].contains(&grid[y - 1][x]);
                let bot = y + 1 != h && [b'L', b'J', b'|'].contains(&grid[y + 1][x]);
                let lef = x != 0 && [b'F', b'L', b'-'].contains(&grid[y][x - 1]);
                let rig = x + 1 != w && [b'7', b'J', b'-'].contains(&grid[y][x + 1]);

                let sum = top as u32 + bot as u32 + lef as u32 + rig as u32;
                if sum == 2 {
                    found = true;
                    grid[y][x] = match (top, bot, lef, rig) {
                        (true, true, false, false) => b'|',
                        (true, false, true, false) => b'J',
                        (true, false, false, true) => b'L',
                        (false, true, true, false) => b'7',
                        (false, true, false, true) => b'F',
                        (false, false, true, true) => b'-',
                        _ => unreachable!(),
                    };

                    continue;
                }

                let top = y != 0 && [b'F', b'7', b'|', b'.'].contains(&grid[y - 1][x]);
                let bot = y + 1 != h && [b'L', b'J', b'|', b'.'].contains(&grid[y + 1][x]);
                let lef = x != 0 && [b'F', b'L', b'-', b'.'].contains(&grid[y][x - 1]);
                let rig = x + 1 != w && [b'7', b'J', b'-', b'.'].contains(&grid[y][x + 1]);

                let sum = top as u32 + bot as u32 + lef as u32 + rig as u32;
                if sum == 2 {
                    found = true;
                    grid[y][x] = match (top, bot, lef, rig) {
                        (true, true, false, false) => b'|',
                        (true, false, true, false) => b'J',
                        (true, false, false, true) => b'L',
                        (false, true, true, false) => b'7',
                        (false, true, false, true) => b'F',
                        (false, false, true, true) => b'-',
                        _ => unreachable!(),
                    };

                    continue;
                }
            }
        }

        if !found {
            break;
        }
    }

    let mut tot = 0;
    for y in 0..h {
        for x in 0..w {
            let base = match grid[y][x] {
                b'|' => 2,
                b'-' => 3,
                b'F' => 5,
                b'7' => 7,
                b'L' => 11,
                b'J' => 13,
                _ => continue,
            };
            let factor = 1 + y + 1000 * x;
            tot += base * factor
        }
    }
    tot as u64
}

#[register]
pub fn part2(input: &str) -> u64 {
    let grid = input
        .lines()
        .map(|l| l.trim().as_bytes().to_vec())
        .collect::<Vec<_>>();

    let (w, h) = (grid[0].len(), grid.len());
    let remaining = grid.iter().flatten().filter(|&&b| b != b'#').count();

    #[derive(Clone)]
    struct State {
        grid: Vec<Vec<u8>>,
        uf: Vec<i32>,
        remaining: usize,
    }

    let mut state = State {
        grid,
        uf: vec![-1; w * h],
        remaining,
    };

    for y in 0..h {
        for x in 0..w {
            let c = state.grid[y][x];
            if c != b'.' && c != b'#' {
                state.assign(c, x, y);
            }
        }
    }

    impl State {
        fn piece(top: bool, bot: bool, lef: bool, rig: bool) -> Option<u8> {
            let sum = top as u32 + bot as u32 + lef as u32 + rig as u32;
            (sum == 2).then(|| match (top, bot, lef, rig) {
                (true, true, false, false) => b'|',
                (true, false, true, false) => b'J',
                (true, false, false, true) => b'L',
                (false, true, true, false) => b'7',
                (false, true, false, true) => b'F',
                (false, false, true, true) => b'-',
                _ => unreachable!(),
            })
        }

        fn root(uf: &mut [i32], w: usize, x: usize, y: usize) -> usize {
            let mut p = w * y + x;
            while uf[p] >= 0 {
                p = uf[p] as usize;
            }
            p
        }

        fn merge(uf: &mut [i32], w: usize, mut p1: usize, x: usize, y: usize) -> bool {
            let mut p2 = Self::root(uf, w, x, y);
            if p1 == p2 {
                return false;
            }

            if uf[p1] > uf[p2] {
                (p1, p2) = (p2, p1);
            }

            uf[p1] += uf[p2];
            uf[p2] = p1 as i32;

            true
        }

        fn solve(&mut self) -> bool {
            if !self.simplify() {
                return false;
            }

            if self.remaining == 0 {
                return true;
            }

            let grid = &mut *self.grid;
            let (w, h) = (grid[0].len(), grid.len());
            let mut min = (5, 0, 0);
            for y in 0..h {
                for x in 0..w {
                    if grid[y][x] != b'.' {
                        continue;
                    }
                    let top = y != 0 && [b'F', b'7', b'|'].contains(&grid[y - 1][x]);
                    let bot = y + 1 != h && [b'L', b'J', b'|'].contains(&grid[y + 1][x]);
                    let lef = x != 0 && [b'F', b'L', b'-'].contains(&grid[y][x - 1]);
                    let rig = x + 1 != w && [b'7', b'J', b'-'].contains(&grid[y][x + 1]);
                    let sum = top as u32 + bot as u32 + lef as u32 + rig as u32;
                    if sum != 1 {
                        continue;
                    }

                    let top = y != 0 && [b'F', b'7', b'|', b'.'].contains(&grid[y - 1][x]);
                    let bot = y + 1 != h && [b'L', b'J', b'|', b'.'].contains(&grid[y + 1][x]);
                    let lef = x != 0 && [b'F', b'L', b'-', b'.'].contains(&grid[y][x - 1]);
                    let rig = x + 1 != w && [b'7', b'J', b'-', b'.'].contains(&grid[y][x + 1]);

                    let sum = top as u32 + bot as u32 + lef as u32 + rig as u32;
                    min = min.min((sum, x, y));
                }
            }

            let (_, x, y) = min;
            let top = y != 0 && [b'F', b'7', b'|'].contains(&grid[y - 1][x]);
            let bot = y + 1 != h && [b'L', b'J', b'|'].contains(&grid[y + 1][x]);
            let lef = x != 0 && [b'F', b'L', b'-'].contains(&grid[y][x - 1]);
            let rig = x + 1 != w && [b'7', b'J', b'-'].contains(&grid[y][x + 1]);

            let top2 = y != 0 && [b'F', b'7', b'|', b'.'].contains(&grid[y - 1][x]);
            let bot2 = y + 1 != h && [b'L', b'J', b'|', b'.'].contains(&grid[y + 1][x]);
            let lef2 = x != 0 && [b'F', b'L', b'-', b'.'].contains(&grid[y][x - 1]);
            let rig2 = x + 1 != w && [b'7', b'J', b'-', b'.'].contains(&grid[y][x + 1]);

            let mut candidates = Vec::new();
            ((top && bot2) || (bot && top2)).then(|| candidates.push(b'|'));
            ((top && lef2) || (lef && top2)).then(|| candidates.push(b'J'));
            ((top && rig2) || (rig && top2)).then(|| candidates.push(b'L'));
            ((bot && lef2) || (lef && bot2)).then(|| candidates.push(b'7'));
            ((bot && rig2) || (rig && bot2)).then(|| candidates.push(b'F'));
            ((lef && rig2) || (rig && lef2)).then(|| candidates.push(b'-'));

            if candidates.is_empty() {
                return false;
            }

            for &c in &candidates[1..] {
                let mut state = self.clone();

                if !state.assign(c, x, y) {
                    continue;
                }

                if state.solve() {
                    *self = state;
                    return true;
                }
            }

            self.assign(candidates[0], x, y) && self.solve()
        }

        fn assign(&mut self, c: u8, x: usize, y: usize) -> bool {
            self.remaining -= 1;
            self.grid[y][x] = c;

            if self.remaining == 0 {
                return true;
            }

            let uf = &mut *self.uf;
            let (w, _) = (self.grid[0].len(), self.grid.len());

            let (x1, y1, x2, y2) = match c {
                b'|' => (x, y - 1, x, y + 1),
                b'J' => (x - 1, y, x, y - 1),
                b'L' => (x + 1, y, x, y - 1),
                b'7' => (x - 1, y, x, y + 1),
                b'F' => (x + 1, y, x, y + 1),
                b'-' => (x - 1, y, x + 1, y),
                _ => unreachable!(),
            };

            if self.grid[y1][x1] != b'.' {
                let p = Self::root(uf, w, x1, y1);
                if !Self::merge(uf, w, p, x, y) {
                    return false;
                }
            }

            if self.grid[y2][x2] != b'.' {
                let p = Self::root(uf, w, x2, y2);
                if !Self::merge(uf, w, p, x, y) {
                    return false;
                }
            }

            true
        }

        fn simplify(&mut self) -> bool {
            let (w, h) = (self.grid[0].len(), self.grid.len());
            loop {
                let mut found = false;

                for y in 0..h {
                    for x in 0..w {
                        let grid = &mut *self.grid;
                        if grid[y][x] != b'.' {
                            continue;
                        }

                        let top = y != 0 && [b'F', b'7', b'|'].contains(&grid[y - 1][x]);
                        let bot = y + 1 != h && [b'L', b'J', b'|'].contains(&grid[y + 1][x]);
                        let lef = x != 0 && [b'F', b'L', b'-'].contains(&grid[y][x - 1]);
                        let rig = x + 1 != w && [b'7', b'J', b'-'].contains(&grid[y][x + 1]);

                        let c = Self::piece(top, bot, lef, rig);

                        let top = y != 0 && [b'F', b'7', b'|', b'.'].contains(&grid[y - 1][x]);
                        let bot = y + 1 != h && [b'L', b'J', b'|', b'.'].contains(&grid[y + 1][x]);
                        let lef = x != 0 && [b'F', b'L', b'-', b'.'].contains(&grid[y][x - 1]);
                        let rig = x + 1 != w && [b'7', b'J', b'-', b'.'].contains(&grid[y][x + 1]);

                        let c = c.or_else(|| Self::piece(top, bot, lef, rig));

                        if let Some(c) = c {
                            found = true;
                            if !self.assign(c, x, y) {
                                return false;
                            }
                        }
                    }
                }

                if !found {
                    break;
                }
            }
            true
        }
    }

    if !state.solve() {
        panic!();
    }

    let mut tot = 0;
    for y in 0..h {
        for x in 0..w {
            let base = match state.grid[y][x] {
                b'|' => 2,
                b'-' => 3,
                b'F' => 5,
                b'7' => 7,
                b'L' => 11,
                b'J' => 13,
                _ => continue,
            };
            let factor = 1 + y + 1000 * x;
            tot += base * factor
        }
    }
    tot as u64
}
