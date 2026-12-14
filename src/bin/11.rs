use std::cmp::Ordering;
use std::ops::Add;
use std::str::FromStr;

advent_of_code::solution!(11);

#[derive(Debug, Clone, Eq, PartialEq)]
enum Instruction {
    Cond(Ordering, isize, Box<Instruction>),
    Linear(bool, isize), // acc * sign + offset
}

impl FromStr for Instruction {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.strip_prefix("acc = ").unwrap_or(s);

        if let Some((instr, cond)) = s.rsplit_once(" if acc ")
            && let Some((ord, val)) = cond.split_once(" ")
        {
            let ord = match ord {
                ">" => Ordering::Greater,
                "<" => Ordering::Less,
                _ => Err("unknown ord")?,
            };

            Ok(Self::Cond(
                ord,
                val.parse().map_err(|_| "not a number")?,
                Box::new(instr.parse()?),
            ))
        } else if s.starts_with("acc + ")
            && let Some((_, val)) = s.rsplit_once(" ")
        {
            Ok(Self::Linear(
                false,
                val.parse().map_err(|_| "not a number")?,
            ))
        } else if let Some(val) = s.strip_suffix(" - acc") {
            Ok(Self::Linear(true, val.parse().map_err(|_| "not a number")?))
        } else {
            Err("Unable to parse")
        }
    }
}

impl Instruction {
    fn exec(&self, acc: isize) -> isize {
        if !self.mutates(acc) {
            return acc
        }

        match self {
            Instruction::Cond(_, _, next) =>  next.exec(acc),
            Instruction::Linear(sign, offset) => (if *sign { -acc } else { acc }).add(*offset),
        }
    }

    fn mutates(&self, acc: isize) -> bool {
        match self {
            Instruction::Cond(ord, val, _) => acc.cmp(&val) == *ord,
            Instruction::Linear(_, _) => true,
        }
    }

    // Runs `self` first, then `next`. A conditional has no single linear form.
    fn compose(&self, next: &Instruction) -> Option<Instruction> {
        match (self, next) {
            (Instruction::Linear(negate1, offset1), Instruction::Linear(negate2, offset2)) => {
                Some(Instruction::Linear(
                    negate1 ^ negate2,
                    (if *negate2 { -offset1 } else { *offset1 }) + offset2,
                ))
            }
            _ => None,
        }
    }
}

struct Piece {
    lo: isize,
    hi: isize,
    map: Instruction, // always a Linear
}

impl Piece {
    fn new(lo: isize, hi: isize, map: Instruction) -> Self {
        Self { lo, hi, map }
    }

    fn apply(self, instr: &Instruction) -> [Option<Piece>; 2] {
        match (&self.map, instr) {
            (Instruction::Linear(_, _), Instruction::Linear(_, _)) => {
                [Some(Self{
                    lo: self.lo,
                    hi: self.hi,
                    map: self.map.compose(instr).unwrap(),
                }), None]
            },
            (Instruction::Linear(_, _), Instruction::Cond(ord, mid, next_instr)) => {
                if self.lo == self.hi {
                    [Some(self), None]
                } else if self.lo <= *mid && self.hi >= *mid {
                    let lo_map = if instr.mutates(self.lo) { self.map.compose(next_instr).unwrap() } else { self.map.clone() };
                    let hi_map = if instr.mutates(self.hi) { self.map.compose(next_instr).unwrap() } else { self.map.clone() };

                    let (lo_mid, hi_mid) = match ord {
                        Ordering::Less => (mid - 1, *mid),
                        Ordering::Greater => (*mid, mid + 1),
                        _ => unreachable!()
                    };

                    [
                        Some(Self{lo: self.lo, hi: lo_mid, map: lo_map}),
                        Some(Self{lo: hi_mid, hi: self.hi, map: hi_map}),
                    ]
                } else  {
                    [Some(self), None]
                }
            },
            _ => [None, None],
        }
    }
}

const LOCATION_ID: isize = 2026;

pub fn part_one(input: &str) -> Option<isize> {
    Some(
        input
            .lines()
            .map(|s| Instruction::from_str(s))
            .filter_map(Result::ok)
            .fold(LOCATION_ID, |acc, instr| instr.exec(acc)),
    )
}

pub fn part_two(input: &str) -> Option<usize> {
    let start_piece = Piece::new(isize::MIN / 4, isize::MAX / 4, Instruction::Linear(false, 0));

    let result = input
        .lines()
        .filter_map(|line| line.parse::<Instruction>().ok())
        .fold(vec![start_piece], |pieces, instr| {
            pieces
                .into_iter()
                .flat_map(|piece| piece.apply(&instr))
                .flatten()
                .collect()
        })
        .into_iter()
        .filter(|piece| {
            let inv_lo = piece.map.exec(piece.lo);
            let inv_hi = piece.map.exec(piece.hi);

            LOCATION_ID >= inv_lo && LOCATION_ID <= inv_hi
        });

    Some(result.count())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(3545));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(40));
    }
}
