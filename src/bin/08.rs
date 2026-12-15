use itertools::FoldWhile::{Continue, Done};
use itertools::Itertools;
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
        let mut indexes = (self.start..self.start + self.size)
            .rev()
            .collect::<Vec<_>>();

        while indexes.iter().any(|idx| *idx >= self.seed.len()) {
            for idx in indexes.iter_mut() {
                if *idx < self.seed.len() {
                    continue;
                }

                let (write_end, steps) = (1..self.size)
                    .fold_while((self.size, 0), |(sum, max), v| {
                        if v < sum {
                            Done((sum, max))
                        } else {
                            Continue((sum + v, v))
                        }
                    })
                    .into_inner();

                let distance = idx.abs_diff((write_end + 1) - steps);

                *idx = steps * 2 + 1 - distance;
            }
        }

        indexes.into_iter().map(|idx: usize| &self.seed[idx..=idx]).join("").to_string()
    }
}

pub fn part_one(input: &str) -> Option<String> {
    Some(Input::from_str(input).unwrap().solve())
}

pub fn part_two(input: &str) -> Option<String> {
    Some(Input::from_str(input).unwrap().solve())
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
