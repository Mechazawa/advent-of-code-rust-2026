use itertools::Itertools;
use std::fmt::Display;
use std::str::FromStr;

advent_of_code::solution!(4);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for Color {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Color::Red),
            'o' => Ok(Color::Orange),
            'y' => Ok(Color::Yellow),
            'g' => Ok(Color::Green),
            'b' => Ok(Color::Blue),
            'v' => Ok(Color::Violet),
            _ => Err(()),
        }
    }
}

impl From<Color> for char {
    fn from(val: Color) -> Self {
        match val {
            Color::Red => 'r',
            Color::Orange => 'o',
            Color::Yellow => 'y',
            Color::Green => 'g',
            Color::Blue => 'b',
            Color::Violet => 'v',
        }
    }
}

#[derive(Debug, Eq, PartialEq, Clone)]
struct Barcode(Vec<Option<Color>>);

impl FromStr for Barcode {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(
            s.trim()
                .chars()
                .map(|c| c.try_into().ok())
                .collect::<Vec<Option<Color>>>(),
        ))
    }
}

impl Barcode {
    fn trim(&self) -> Self {
        for size in 1..self.0.len() {
            if let Ok(result) = self.try_fit(size) {
                return result;
            }
        }

        Self(self.0.clone())
    }

    fn try_fit(&self, size: usize) -> Result<Self, ()> {
        let mut slice = self.0[0..size].to_vec();

        for i in (size..self.0.len()).step_by(size) {
            for j in 0..size {
                let entry = slice.get_mut(j).unwrap(); // Should never panic, todo make safer
                let other = self.0.get(j + i).copied().unwrap_or_default();

                if other.is_some_and(|oc| entry.get_or_insert(oc) != &oc) {
                    return Err(());
                }
            }
        }

        Ok(Self(slice))
    }

    fn len(&self) -> usize {
        self.0.len()
    }
}

impl Display for Barcode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for entry in &self.0 {
            if let Some(color) = entry {
                let c: char = (*color).into();

                write!(f, "{c}")?;
            } else {
                write!(f, "?")?;
            }
        }

        Ok(())
    }
}

#[must_use]
pub fn part_one(input: &str) -> Option<usize> {
    Some(
        input
            .lines()
            .filter_map(|line| line.parse::<Barcode>().ok())
            .map(|code| code.trim().len())
            .sum(),
    )
}

#[must_use]
pub fn part_two(input: &str) -> Option<usize> {
    Some(input.lines().join("").parse::<Barcode>().ok()?.trim().len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result: usize =
            part_one(&advent_of_code::template::read_file("examples", DAY)).unwrap();

        assert_eq!(result, 16);
    }

    #[test]
    fn test_part_one_repeating_pattern() {
        assert_eq!(part_one("rgbrgbrgbr"), Some(3));
    }

    #[test]
    fn test_part_one_leading_illegible() {
        assert_eq!(part_one("?rv"), Some(2));
    }

    #[test]
    fn test_part_one_five_instructions() {
        assert_eq!(part_one("o??v???y"), Some(5));
    }

    #[test]
    fn test_part_one_four_instructions() {
        assert_eq!(part_one("??bg?v??"), Some(4));
    }

    #[test]
    fn test_part_one_single_known_color() {
        assert_eq!(part_one("??b?????"), Some(1));
    }

    #[test]
    fn test_part_one_fully_illegible() {
        assert_eq!(part_one("???"), Some(1));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(16));
    }
}
