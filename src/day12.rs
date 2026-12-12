use std::{
    array,
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet},
};

use quest_helper::register;

const LEF: usize = 0;
const RIG: usize = 1;
const TOP: usize = 2;
const BOT: usize = 3;

type SolsSingle = Vec<(usize, u64, usize)>;
type SolsMany = [HashMap<usize, SolsSingle>; 4];

fn solve_mun(room: &[&[u8]], x: usize, y: usize) -> Option<SolsSingle> {
    if room[y][x] == b'#' {
        return None;
    }

    let (w, h) = (room[0].len(), room.len());

    let mut destinations = Vec::new();
    let mut frontier = vec![(x, y)];
    let mut next = Vec::new();
    let mut seen = HashSet::new();
    let mut d = 0;

    while !frontier.is_empty() {
        for (x, y) in frontier.drain(..) {
            if !seen.insert((x, y)) {
                continue;
            }

            if d != 0 {
                (x == 0).then(|| destinations.push((y, d, RIG)));
                (x == w - 1).then(|| destinations.push((y, d, LEF)));
                (y == 0).then(|| destinations.push((x, d, BOT)));
                (y == h - 1).then(|| destinations.push((x, d, TOP)));
            }

            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x.wrapping_add_signed(dx), y.wrapping_add_signed(dy));
                if nx < w && ny < h && room[ny][nx] != b'#' {
                    next.push((nx, ny));
                }
            }
        }

        d += 1;
        (frontier, next) = (next, frontier);
    }

    (!destinations.is_empty()).then(|| destinations)
}

fn solve_rec(
    room: &[&[u8]],
    sols: &[Option<SolsMany>; 256],
    rx: usize,
    ry: usize,
    iw: usize,
    ih: usize,
    dir: usize,
) -> impl Iterator<Item = (usize, SolsSingle)> {
    let (rw, rh) = (room[0].len(), room.len());

    let r = room[ry][rx] as usize;
    let sol = sols[r].as_ref().unwrap();

    sol[dir].keys().filter_map(move |&c| {
        let mut queue = BinaryHeap::from([(Reverse(0), rx, ry, c, dir)]);
        let mut seen = HashSet::new();
        let mut destinations = Vec::new();

        while let Some((Reverse(d), rx, ry, c, dir)) = queue.pop() {
            if !seen.insert((rw * ry + rx, 4 * c + dir)) {
                continue;
            }

            let r = room[ry][rx];
            let sol = sols[r as usize].as_ref().unwrap()[dir].get(&c);
            let Some(sol) = sol else { continue };

            for &(nc, nd, ndir) in sol {
                let d = d + nd;
                let (drx, dry) = [(1, 0), (-1, 0), (0, 1), (0, -1)][ndir];
                let (nrx, nry) = (rx.wrapping_add_signed(drx), ry.wrapping_add_signed(dry));
                if nrx < rw && nry < rh {
                    queue.push((Reverse(d + 1), nrx, nry, nc, ndir));
                } else {
                    let o = [iw * rx, ih * ry][(ndir <= RIG) as usize];
                    destinations.push((o + nc, d, ndir));
                }
            }
        }

        let o = [iw * rx, ih * ry][(dir <= RIG) as usize];
        (!destinations.is_empty()).then(|| (o + c, destinations))
    })
}

#[register]
pub fn part1(input: &str) -> u64 {
    let mut mun_rooms = [const { None }; 256];
    let mut rec_rooms = [const { None }; 256];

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
        mun_rooms[room_id as usize] = Some(mundane);
        rec_rooms[room_id as usize] = Some(recursive);
    }

    let mut solved_rooms = [const { None::<SolsMany> }; 256];
    let (mut rw, mut rh) = (1, 1);
    for (r, room) in mun_rooms.iter().enumerate() {
        let Some(room) = room else { continue };
        (rw, rh) = (room[0].len(), room.len());

        let solved_room = solved_rooms[r].insert(array::from_fn(|_| HashMap::new()));

        for x in 0..rw {
            solved_room[TOP].extend(solve_mun(room, x, 0).map(|d| (x, d)));
            solved_room[BOT].extend(solve_mun(room, x, rh - 1).map(|d| (x, d)));
        }
        for y in 0..rh {
            solved_room[LEF].extend(solve_mun(room, 0, y).map(|d| (y, d)));
            solved_room[RIG].extend(solve_mun(room, rw - 1, y).map(|d| (y, d)));
        }
    }

    let (mut iw, mut ih) = (rw, rh);

    for _ in 0..8 {
        let mut new_solved_rooms = [const { None::<SolsMany> }; 256];
        for (r, room) in rec_rooms.iter().enumerate() {
            let Some(room) = room else { continue };
            (rw, rh) = (room[0].len(), room.len());

            let solved_room = new_solved_rooms[r].insert(array::from_fn(|_| HashMap::new()));

            for rx in 0..rw {
                solved_room[TOP].extend(solve_rec(room, &solved_rooms, rx, 0, iw, ih, TOP));
                solved_room[BOT].extend(solve_rec(room, &solved_rooms, rx, rh - 1, iw, ih, BOT));
            }
            for ry in 0..rh {
                solved_room[LEF].extend(solve_rec(room, &solved_rooms, 0, ry, iw, ih, LEF));
                solved_room[RIG].extend(solve_rec(room, &solved_rooms, rw - 1, ry, iw, ih, RIG));
            }
        }
        solved_rooms = new_solved_rooms;
        (iw, ih) = (iw * rw, ih * rh);
    }

    let r = b'T' as usize;
    let room = rec_rooms[r].as_ref().unwrap();
    (0..room.len())
        .flat_map(|ry| solve_rec(room, &solved_rooms, 0, ry, iw, ih, LEF))
        .flat_map(|(_, sol)| sol)
        .filter(|&(_, _, side)| side == LEF)
        .map(|(_, d, _)| d)
        .min()
        .unwrap()
}
