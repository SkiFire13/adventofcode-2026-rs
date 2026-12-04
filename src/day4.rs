use quest_helper::register;

fn solve_line(line: &[u8], tmp: &mut Vec<u8>) -> u64 {
    'i: for i in 1..line.len() {
        tmp.clear();
        tmp.resize(i, b'?');

        for j in 0..line.len() {
            if line[j] != b'?' {
                if tmp[j % i] != line[j] && tmp[j % i] != b'?' {
                    continue 'i;
                }
                tmp[j % i] = line[j];
            }
        }

        return i as u64;
    }

    return line.len() as u64;
}

#[register]
pub fn part1(input: &str) -> u64 {
    let mut tot = 0;
    let mut tmp = Vec::with_capacity(8);

    for line in input.lines() {
        tot += solve_line(line.as_bytes(), &mut tmp);
    }

    tot as u64
}

#[register]
pub fn part2(input: &str) -> u64 {
    let line = input
        .lines()
        .map(|l| l.trim().bytes())
        .flatten()
        .collect::<Vec<_>>();

    solve_line(&line, &mut Vec::with_capacity(line.len()))
}
