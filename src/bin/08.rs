use rayon::iter::ParallelIterator;
use itertools::Itertools;
use rayon::prelude::IntoParallelRefMutIterator;
use std::str::FromStr;

advent_of_code::solution!(8);

#[derive(Debug, Clone)]
struct Input {
    seed: String,
    start: usize,
    size: usize,
}

impl FromStr for Input {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let lines: Vec<_> = s
            .trim()
            .lines()
            .map(|s| s.split_once(": ").unwrap().1)
            .collect();

        assert_eq!(lines.len(), 3);

        Ok(Self {
            seed: lines[0].into(),
            start: (lines[1] as &str)
                .parse::<usize>()
                .map_err(|_| "Password start not parseable")?,
            size: (lines[2] as &str)
                .parse::<usize>()
                .map_err(|_| "Password size not parseable")?,
        })
    }
}

impl Input {
    fn solve(&self) -> String {
        let mut indexes = (self.start - 1..self.start - 1 + self.size).collect::<Vec<_>>();
        let seed_len = self.seed.len();

        while indexes.iter().any(|idx| *idx >= seed_len) {
            indexes
                .par_iter_mut()
                .filter(|idx| **idx >= seed_len)
                .for_each(|idx| {
                    let (block_start, step) = (1..)
                        .map(|step| (seed_len + step * (step - 1) / 2, step))
                        .take_while(|(block_start, _)| block_start <= idx)
                        .last()
                        .unwrap();

                    *idx = 2 * step - 2 - (*idx - block_start);
                })
        }

        indexes
            .into_iter()
            .map(|idx: usize| &self.seed[idx..=idx])
            .join("")
            .to_string()
    }
}

pub fn part_one(input: &str) -> Option<String> {
    Some(Input::from_str(input).unwrap().solve())
}

pub fn part_two(input: &str) -> Option<String> {
    let mut input = Input::from_str(input).unwrap();

    input.start = input.start + 100000000000000;

    Some(input.solve())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("dceacbed".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("edebcaac".to_string()));
    }
}
