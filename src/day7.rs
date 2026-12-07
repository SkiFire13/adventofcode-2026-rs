use core::panic;
use std::collections::HashMap;

use quest_helper::register;

#[derive(Clone, Copy)]
enum Location<'i> {
    XY(i64, i64),
    DXU(i64, i64, &'i str),
    Between(&'i str, &'i str),
}

fn parse<'i>(input: &'i str) -> impl Iterator<Item = (&'i str, Location<'i>)> {
    input.lines().map(|line| {
        let (n, rest) = line.split_once(" is ").unwrap();
        if let Some(loc) = rest.strip_prefix("at ") {
            let (x, y) = loc.split_once(',').unwrap();
            let x = x.parse().unwrap();
            let y = y.parse().unwrap();
            (n, Location::XY(x, y))
        } else if let Some(rest) = rest.strip_prefix("between ") {
            let (a, b) = rest.split_once(" and ").unwrap();
            (n, Location::Between(a, b))
        } else {
            let (dxy, m) = rest.split_once(" from ").unwrap();
            let (dx, dy) = dxy.split_once(',').unwrap();
            let dx = dx.trim_start_matches('+').parse().unwrap();
            let dy = dy.trim_start_matches('+').parse().unwrap();
            (n, Location::DXU(dx, dy, m))
        }
    })
}

#[register]
pub fn part1(input: &str) -> String {
    let mut locs = HashMap::new();
    for (n, loc) in parse(input) {
        locs.entry(n).or_insert_with(Vec::new).push(loc);
    }

    fn find<'i>(locs: &HashMap<&'i str, Vec<Location<'i>>>, n: &'i str) -> (i64, i64) {
        for &loc in locs.get(n).into_iter().flatten() {
            match loc {
                Location::XY(x, y) => return (x, y),
                Location::DXU(dx, dy, m) => {
                    let (x, y) = find(locs, m);
                    return (x + dx, y + dy);
                }
                Location::Between(n, m) => {
                    let (xn, yn) = find(locs, n);
                    let (xm, ym) = find(locs, m);
                    return ((xn + xm) / 2, (yn + ym) / 2);
                }
            }
        }
        panic!()
    }

    let (x, y) = find(&locs, "SHOVEL");
    format!("{x},{y}")
}

#[register]
pub fn part2(input: &str) -> String {
    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
    struct Rat(i64, i64);

    const fn gcd(a: i64, b: i64) -> i64 {
        if a == 0 { b } else { gcd(b % a, a) }
    }

    const fn int(num: i64) -> Rat {
        Rat(num, 1)
    }

    const fn rat(mut num: i64, mut den: i64) -> Rat {
        if den < 0 {
            (num, den) = (-num, -den)
        }

        if num == 0 {
            den = 1;
        }

        let g = gcd(num, den);
        debug_assert!(den / g != 0);
        Rat(num / g, den / g)
    }

    let div = |Rat(an, ad), Rat(bn, bd)| rat(an * bd, bn * ad);
    let mul = |Rat(an, ad), Rat(bn, bd)| rat(an * bn, ad * bd);
    let sub = |Rat(an, ad), Rat(bn, bd)| rat(an * bd - bn * ad, ad * bd);
    let neg = |Rat(n, d)| Rat(-n, d);
    let as_int = |Rat(n, d)| n / d;

    let mut var_to_id = HashMap::new();
    let mut var_to_id = |var| {
        let next_id = var_to_id.len();
        *var_to_id.entry(var).or_insert(next_id)
    };

    let var_x = var_to_id("X");

    let mut eqs = Vec::new();
    let mut add_eq = |mut vars: Vec<_>, x, y| {
        vars.sort_unstable();
        vars.push((usize::MAX - 2, int(x)));
        vars.push((usize::MAX - 1, int(y)));
        eqs.push(vars);
    };

    for (p, loc) in parse(input) {
        let p = var_to_id(p);
        match loc {
            Location::XY(x, y) => add_eq(vec![(p, int(1))], x, y),
            Location::DXU(dx, dy, q) => {
                let q = var_to_id(q);
                add_eq(vec![(p, int(1)), (q, int(-1))], dx, dy);
            }
            Location::Between(q1, q2) => {
                let q1 = var_to_id(q1);
                let q2 = var_to_id(q2);
                add_eq(vec![(p, int(2)), (q1, int(-1)), (q2, int(-1))], 0, 0);
            }
        }
    }

    for i in 0..eqs.len() {
        let (vi, ci) = eqs[i][0];

        for (_, ck) in &mut eqs[i] {
            *ck = div(*ck, ci);
        }

        for j in (0..eqs.len()).filter(|&j| j != i) {
            if let Some(&(_, cj)) = eqs[j].iter().find(|&&(vj, _)| vi == vj) {
                let mut kj = 0;

                for ki in 0..eqs[i].len() {
                    let (vki, cki) = eqs[i][ki];
                    let s = mul(cki, cj);

                    while kj < eqs[j].len() && eqs[j][kj].0 < vki {
                        kj += 1;
                    }

                    if kj < eqs[j].len() && eqs[j][kj].0 == vki {
                        eqs[j][kj].1 = sub(eqs[j][kj].1, s);
                        if eqs[j][kj].1 == int(0) {
                            eqs[j].remove(kj);
                        } else {
                            kj += 1;
                        }
                    } else {
                        eqs[j].insert(kj, (vki, neg(s)));
                        kj += 1;
                    }
                }
            }
        }
    }

    for eq in eqs {
        if eq[0].0 == var_x {
            let (_, x) = eq[1];
            let (_, y) = eq[2];
            return format!("{},{}", as_int(x), as_int(y));
        }
    }

    unreachable!()
}
