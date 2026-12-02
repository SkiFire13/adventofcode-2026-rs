use quest_helper::register;

#[register]
pub fn part1(input: &str) -> u64 {
    let input = input.trim().as_bytes();
    let mut prev = 0;
    let mut tot = 0;

    for &b in input {
        let curr = b"roygbv".iter().position(|&c| b == c).unwrap();
        tot += if curr > prev {
            curr - prev
        } else {
            curr + 6 - prev
        };
        prev = curr;
    }

    tot as u64
}

#[register]
pub fn part2(input: &str) -> u64 {
    let mut counts = [0; 6];

    for b in input.trim().bytes() {
        let idx = b"rvbgyo".iter().position(|&c| b == c).unwrap();
        counts[idx] += 1;
    }

    let mut prev = 0;
    let mut tot = 0;

    for curr in [0, 5, 4, 3, 2, 1] {
        for _ in 0..counts[curr] {
            tot += if curr > prev {
                curr - prev
            } else {
                curr + 6 - prev
            };
            prev = curr;
        }
    }

    tot as u64
}
