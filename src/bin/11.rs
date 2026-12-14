use rayon::iter::ParallelIterator;
use std::cmp::Ordering;
use std::str::FromStr;
use rayon::iter::ParallelBridge;

advent_of_code::solution!(11);

#[derive(Debug, Clone, Eq, PartialEq)]
enum Instruction {
    Cond(Ordering, isize, Box<Instruction>),
    Add(isize), // acc + x
    Sub(isize), // x - acc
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
            Ok(Self::Add(val.parse().map_err(|_| "not a number")?))
        } else if let Some(val) = s.strip_suffix(" - acc") {
            Ok(Self::Sub(val.parse().map_err(|_| "not a number")?))
        } else {
            Err("Unable to parse")
        }
    }
}

impl Instruction {
    fn exec(&self, acc: isize) -> isize {
        match self {
            Instruction::Cond(ord, val, next) => {
                if acc.cmp(&val) == *ord {
                    next.exec(acc)
                } else {
                    acc
                }
            }
            Instruction::Add(val) => acc + val,
            Instruction::Sub(val) => val - acc,
        }
    }
}

pub fn part_one(input: &str) -> Option<isize> {
    Some(
        input
            .lines()
            .map(|s| Instruction::from_str(s))
            .filter_map(Result::ok)
            .fold(2026, |acc, instr| instr.exec(acc)),
    )
}

pub fn part_two(input: &str) -> Option<isize> {
    None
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
        assert_eq!(result, None);
    }
}
