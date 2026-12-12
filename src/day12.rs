use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet},
};

use quest_helper::register;

#[register]
pub fn part1(input: &str) -> u64 {
    let mut rooms = HashMap::new();

    for line in input.split("\n\n\n") {
        let line = line.strip_prefix("Room \"").unwrap();
        let (room_id, rest) = line.split_once("\":\n\n").unwrap();
        let (recursive, mundane) = rest.split_once("\n\n").unwrap();
        let room_id = room_id.as_bytes()[0];
        let recursive = recursive
            .lines()
            .map(|l| l.trim().as_bytes())
            .collect::<Box<_>>();
        let mundane = mundane
            .lines()
            .map(|l| l.trim().as_bytes())
            .collect::<Box<_>>();

        rooms.insert(room_id, [recursive, mundane]);
    }

    const fn encode_dir(dx: isize, dy: isize) -> usize {
        const MAP: [usize; 9] = {
            let mut map = [0; 9];
            let mut i = 0;
            while i < 4 {
                let (dx, dy) = decode_dir(i);
                map[(3 * (dx + 1) + dy) as usize] = i;
                i += 1;
            }
            map
        };
        MAP[(3 * (dx + 1) + dy) as usize]
    }

    const fn decode_dir(i: usize) -> (isize, isize) {
        [(1, 0), (-1, 0), (0, 1), (0, -1)][i]
    }

    fn door(dx: isize, dy: isize, w: usize, h: usize) -> (usize, usize) {
        ((w / 2) * (dx + 1) as usize, (h / 2) * (dy + 1) as usize)
    }

    fn visit_rec<'c>(
        room: u8,
        level: usize,
        (dx, dy): (isize, isize),
        rooms: &HashMap<u8, [Box<[&[u8]]>; 2]>,
        cache: &'c mut HashMap<(u8, usize, usize), [u64; 4]>,
    ) -> &'c [u64; 4] {
        if level == 0 {
            return &[1; 4];
        }

        let diri = encode_dir(dx, dy);
        if !cache.contains_key(&(room, level, diri)) {
            let grid = &*rooms[&room][(level == 1) as usize];
            let (w, h) = (grid[0].len(), grid.len());
            let (x, y) = door(dx, dy, w, h);
            let mut distances = [u64::MAX; 4];
            let mut seen = HashSet::new();
            let mut queue = BinaryHeap::from([(Reverse(0), x, y, dx, dy)]);
            while let Some((Reverse(d), x, y, dx, dy)) = queue.pop() {
                if !seen.insert((x, y)) {
                    continue;
                }

                for (diri, &e) in visit_rec(grid[y][x], level - 1, (dx, dy), rooms, cache)
                    .into_iter()
                    .enumerate()
                {
                    if e == u64::MAX {
                        continue;
                    }
                    let (dx, dy) = decode_dir(diri);

                    if (x, y) == door(dx, dy, w, h) {
                        distances[encode_dir(dx, dy)] = d + e;
                    } else if grid[y][x] != b'#' {
                        let (nx, ny) = (x.wrapping_add_signed(dx), y.wrapping_add_signed(dy));
                        let (ndx, ndy) = (-dx, -dy);
                        if nx < w && ny < h {
                            queue.push((Reverse(d + e), nx, ny, ndx, ndy));
                        }
                    }
                }
            }
            cache.insert((room, level, diri), distances);
        }
        &cache[&(room, level, diri)]
    }

    let mut cache = HashMap::new();
    let res = visit_rec(b'T', 10, (-1, 0), &rooms, &mut cache);
    res[encode_dir(1, 0)] - 1
}
