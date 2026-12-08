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
    (start..start + length)
        .map(|mut i| {
            while i >= seed.len() {
                let d = i - seed.len();
                let n = (1 + usize::isqrt(8 * d + 1)) / 2;
                let k = d - n * (n - 1) / 2;
                i = 2 * n - 2 - k;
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
