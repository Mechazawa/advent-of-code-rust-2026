use itertools::Itertools;
use rayon::iter::ParallelIterator;
use rayon::prelude::{
    IntoParallelIterator, IntoParallelRefIterator, ParallelBridge, ParallelSliceMut,
};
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
            return acc;
        }

        match self {
            Instruction::Cond(_, _, next) => next.exec(acc),
            Instruction::Linear(sign, offset) => (if *sign { -acc } else { acc }).add(*offset),
        }
    }

    fn mutates(&self, acc: isize) -> bool {
        match self {
            Instruction::Cond(ord, val, _) => acc.cmp(&val) == *ord,
            Instruction::Linear(_, _) => true,
        }
    }

    fn inverse(&self, acc: isize) -> Option<isize> {
        match self {
            Instruction::Linear(true, offset) => Some(offset - acc),
            Instruction::Linear(false, offset) => Some(acc - offset),
            Instruction::Cond(_, _, _) => None,
        }
    }

    // Every input piece that this instruction sends into `piece`.
    fn preimage(&self, piece: &Piece) -> [Option<Piece>; 2] {
        match self {
            Instruction::Linear(_, _) => {
                let lo = self.inverse(piece.0).unwrap();
                let hi = self.inverse(piece.1).unwrap();

                [Some(Piece(lo.min(hi), lo.max(hi))), None]
            }
            Instruction::Cond(ord, threshold, next) => {
                let (holds, fails) = match ord {
                    Ordering::Less => (
                        Piece(isize::MIN, threshold - 1),
                        Piece(*threshold, isize::MAX),
                    ),
                    _ => (
                        Piece(threshold + 1, isize::MAX),
                        Piece(isize::MIN, *threshold),
                    ),
                };
                let [moved, _] = next.preimage(piece);

                [
                    piece.intersect(&fails),
                    moved.and_then(|moved| moved.intersect(&holds)),
                ]
            }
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

struct Piece(isize, isize);

impl Piece {
    fn intersect(&self, other: &Piece) -> Option<Piece> {
        let piece = Piece(self.0.max(other.0), self.1.min(other.1));

        (piece.0 <= piece.1).then_some(piece)
    }
}

pub fn part_two(input: &str) -> Option<usize> {
    let pieces = input
        .lines()
        .rev()
        .filter_map(|line| line.parse::<Instruction>().ok())
        .fold(vec![Piece(LOCATION_ID, LOCATION_ID)], |pieces, instr| {
            pieces
                .iter()
                .flat_map(|piece| instr.preimage(piece))
                .flatten()
                .sorted_unstable_by_key(|piece| piece.0)
                .fold(Vec::new(), |mut merged, Piece(lo, hi)| {
                    match merged.last_mut() {
                        Some(Piece(_, last_hi)) if lo <= *last_hi + 1 => {
                            *last_hi = (*last_hi).max(hi)
                        }
                        _ => merged.push(Piece(lo, hi)),
                    }

                    merged
                })
        });

    Some(
        pieces
            .iter()
            .map(|Piece(lo, hi)| (hi - lo + 1) as usize)
            .sum(),
    )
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
