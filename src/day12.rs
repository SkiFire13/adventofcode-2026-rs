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

    let (mut rw, mut rh) = (1, 1);
    let (mut iw, mut ih) = (1, 1);

    let mut solved_rooms = [const { None::<SolsMany> }; 256];
    solved_rooms[b'#' as usize] = Some(array::from_fn(|_| HashMap::new()));
    solved_rooms[b'.' as usize] = Some(array::from_fn(|dir| {
        let next = [(0, 0, TOP), (0, 0, BOT), (0, 0, LEF), (0, 0, RIG)]
            .into_iter()
            .filter(|&(_, _, ndir)| ndir != dir ^ 1)
            .collect();
        HashMap::from([(0, next)])
    }));

    for i in 0..9 {
        let mut new_solved_rooms = [const { None::<SolsMany> }; 256];
        let rooms = if i == 0 { &mun_rooms } else { &rec_rooms };
        for (r, room) in rooms.iter().enumerate() {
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
