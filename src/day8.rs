use quest_helper::register;

fn parse(input: &str) -> (&str, usize, usize) {
    let input = input.trim().strip_prefix("Seed: ").unwrap();
    let (seed, rest) = input.split_once("\nPassword start: ").unwrap();
    let (start, length) = rest.split_once("\nPassword length: ").unwrap();

    let start = start.parse::<usize>().unwrap() - 1;
    let length = length.parse::<usize>().unwrap();

    (seed, start, length)
}

fn solve(seed: &str, start: usize, length: usize) -> String {
    let goal = start + length;

    let mut password_len = seed.len();
    let mut es = 0;
    let mut el = 1;

    let mut ranges = Vec::new();

    while password_len <= goal {
        ranges.push((password_len + el, es));
        password_len += el;
        es += 1;
        el += 1;
    }

    (start..goal)
        .map(|mut i| {
            while i >= seed.len() {
                let j = ranges.partition_point(|&(e, _)| e <= i);
                let (e, ps) = ranges[j];
                i = ps + (e - 1 - i);
            }

            seed.as_bytes()[i] as char
        })
        .collect()
}

#[register]
pub fn part1(input: &str) -> String {
    let (seed, start, length) = parse(input);
    solve(seed, start, length)
}

#[register]
pub fn part2(input: &str) -> String {
    let (seed, start, length) = parse(input);
    solve(seed, start + 100000000000000, length)
}
