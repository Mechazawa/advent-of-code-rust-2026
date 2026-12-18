use std::str::FromStr;

advent_of_code::solution!(9);

enum Tile {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    CornerDownRight,
    CornerDownLeft,
    CornerUpRight,
    CornerUpLeft,
}

impl Tile {
    fn base_print_time(&self) -> usize {
        match self {
            Self::Vertical => 2,
            Self::Horizontal => 3,
            Self::CornerDownRight => 5,
            Self::CornerDownLeft => 7,
            Self::CornerUpRight => 11,
            Self::CornerUpLeft => 13,
            _ => 0,
        }
    }
}

impl TryFrom<char> for Tile {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Self::Obstruction),
            '.' => Ok(Self::Damaged),
            '|' => Ok(Self::Vertical),
            '-' => Ok(Self::Horizontal),
            'F' => Ok(Self::CornerDownRight),
            '7' => Ok(Self::CornerDownLeft),
            'L' => Ok(Self::CornerUpRight),
            'J' => Ok(Self::CornerUpLeft),
            _ => Err(()),
        }
    }
}

struct Mainboard(Vec<Vec<Tile>>);

impl Mainboard {
    fn print_time(&self) -> usize {
        self.0.iter().enumerate().fold(0, |acc, (y, row)| {
            todo!()
        })
    }
}

impl FromStr for Mainboard {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let result = Vec::new();

        for line in s.lines() {
            let mut row = Vec::new();

            for char in line.chars() {
                row.push(Tile::try_from(char)?);
            }
        }

        Ok(Mainboard(result))
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    None
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tiny_board_time() {
        let board = Mainboard::from_str("F-7\n|#|\nL-J").unwrap();

        assert_eq!(board.print_time(), 50104);
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
