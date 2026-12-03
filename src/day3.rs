use quest_helper::register;

#[register]
pub fn part1(input: &str) -> u64 {
    let grid = input
        .lines()
        .map(|l| l.trim().as_bytes())
        .collect::<Vec<_>>();

    let mut tot = 0;
    for s in 1..grid.len() {
        for i in 0..grid.len() - s {
            for j in 0..grid.len() - s {
                if grid[i][j] == b'#'
                    && grid[i][j + s] == b'#'
                    && grid[i + s][j] == b'#'
                    && grid[i + s][j + s] == b'#'
                {
                    tot += 1;
                }
            }
        }
    }

    tot
}

#[register]
pub fn part2(input: &str) -> u64 {
    let rows = input
        .lines()
        .map(|l| l.trim().as_bytes())
        .collect::<Vec<_>>();

    let mut tot = 0;
    for y in 0..rows.len() - 1 {
        for x in 0..rows.len() - 1 {
            if rows[y][x] != b'#' {
                continue;
            }

            let d1max = rows.len() - x - 1;
            let d2max = x;
            let d12max = rows.len() - y - 1;

            for d12 in 1..d12max.min(d1max + d2max) + 1 {
                for d1 in 1.max(d12.saturating_sub(d2max))..d1max.min(d12) + 1 {
                    let d2 = d12 - d1;

                    if rows[y + d2][x + d1] == b'#'
                        && rows[y + d1][x - d2] == b'#'
                        && rows[y + d1 + d2][x - d2 + d1] == b'#'
                    {
                        tot += 1;
                    }
                }
            }
        }
    }
    tot
}
