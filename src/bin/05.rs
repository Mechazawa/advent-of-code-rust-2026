use itertools::Itertools;
use rayon::iter::ParallelBridge;
use rayon::iter::ParallelIterator;
use rayon::prelude::{FromParallelIterator, IntoParallelRefIterator, ParallelExtend};
use std::collections::BTreeSet;
use std::str::FromStr;

advent_of_code::solution!(5);

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(char, char),
    Octal,
    Backspace,
}

impl FromStr for Button {
    type Err = &'static str;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let input = input.replace('[', "").replace(']', "");

        if input == "oct" {
            Ok(Button::Octal)
        } else if input == "bksp" {
            Ok(Button::Backspace)
        } else if input.len() == 1
            && let Ok(num) = input.parse::<usize>()
        {
            Ok(Button::Append(num))
        } else if input.starts_with("/")
            && let Ok(num) = input[1..].parse::<usize>()
        {
            Ok(Button::Divide(num))
        } else if input.starts_with("*")
            && let Ok(num) = input[1..].parse::<usize>()
        {
            Ok(Button::Multiply(num))
        } else if input.len() == 4 && input[1..3] == *"->" {
            let chars = input.chars().collect::<Vec<_>>();

            Ok(Button::Replace(chars[0], chars[3]))
        } else {
            Err("Unkown button")
        }
    }
}

impl Button {
    fn apply(&self, value: usize) -> usize {
        match self {
            Button::Append(i) => (value * 10) + i,
            Button::Multiply(i) => value * i,
            Button::Divide(i) => value / i,
            Button::Replace(ca, cb) => value
                .to_string()
                .replace(&ca.to_string(), &cb.to_string())
                .parse()
                .unwrap_or_default(),
            Button::Octal => {
                let mut value = value;
                let mut place = 1;
                let mut result = 0;

                while value > 0 {
                    result += (value % 8) * place;
                    value /= 8;
                    place *= 10;
                }

                result
            }
            Button::Backspace => value / 10,
        }
    }
}

pub fn part_one(input: &str) -> Option<usize> {
    let buttons = input
        .trim()
        .split(' ')
        .filter_map(|str| str.parse::<Button>().ok())
        .collect::<Vec<_>>();

    let counts: [usize; _] = [1, 2, 3];

    let possible = BTreeSet::from_par_iter(counts.par_iter().flat_map(|size| {
        buttons
            .repeat(*size)
            .into_iter()
            .permutations(*size)
            .par_bridge()
            .map(|seq| seq.iter().fold(0, |acc, b| b.apply(acc)))
            .filter(|value| *value > 0)
    }));

    Some(possible.iter().sum())
}

pub fn part_two(input: &str) -> Option<usize> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }

    #[test]
    fn test_parser() {
        assert_eq!("[oct]".parse(), Ok(Button::Octal));
        assert_eq!("bksp".parse(), Ok(Button::Backspace));
        assert_eq!("7".parse(), Ok(Button::Append(7)));
        assert_eq!("/9".parse(), Ok(Button::Divide(9)));
        assert_eq!("*0".parse(), Ok(Button::Multiply(0)));
        assert_eq!("1->9".parse(), Ok(Button::Replace('1', '9')));
    }
}
