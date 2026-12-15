use std::str::FromStr;

advent_of_code::solution!(3);

struct Grid(Vec<Vec<bool>>);

impl Grid {
    fn get(&self, x: usize, y: usize) -> bool {
        *self.0.get(y).and_then(|row| row.get(x)).unwrap_or(&false)
    }

    fn width(&self) -> usize {
        self.0.len()
    }

    fn height(&self) -> usize {
        self.0.first().map_or(0, std::vec::Vec::len)
    }

    fn count_squares(&self, x: usize, y: usize) -> usize {
        if !self.get(x, y) {
            return 0;
        }

        let mut count = 0;

        for xx in x + 1..self.width() {
            if !self.get(xx, y) {
                continue;
            }

            let distance = xx - x;

            if self.get(xx, y + distance) && self.get(x, y + distance) {
                count += 1;
            }
        }

        count
    }
}

impl FromStr for Grid {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let output = s
            .trim()
            .lines()
            .map(|l| l.chars().map(|c| c == '#').collect())
            .collect();

        Ok(Grid(output))
    }
}

#[must_use]
pub fn part_one(input: &str) -> Option<usize> {
    let grid = Grid::from_str(input).ok()?;
    let mut count = 0;

    for x in 0..grid.width() - 1 {
        for y in 0..grid.height() - 1 {
            count += grid.count_squares(x, y);
        }
    }

    Some(count)
}

#[must_use]
pub fn part_two(_input: &str) -> Option<usize> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one_one_square_a() {
        let result = part_one(
            "#...#\n\
            .....\n\
            .....\n\
            .....\n\
            #...#",
        );
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_one_one_square_b() {
        let result = part_one(
            ".#..#\n\
            .....\n\
            .....\n\
            .#..#\n\
            .....",
        );
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_one_one_square_c() {
        let result = part_one(
            ".....\n\
            .....\n\
            .##..\n\
            .##..\n\
            .....",
        );
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_one_one_square_d() {
        let result = part_one(
            "#.###\n\
            .##.#\n\
            ##.##\n\
            .#.#.\n\
            .##.#",
        );
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_one_two_squares_a() {
        let result = part_one(
            "#..#\n\
            .##.\n\
            .##.\n\
            #..#",
        );
        assert_eq!(result, Some(2));
    }

    #[test]
    fn test_part_one_two_squares_b() {
        let result = part_one(
            "#...#\n\
            .....\n\
            ..#.#\n\
            .....\n\
            #.#.#",
        );
        assert_eq!(result, Some(2));
    }

    #[test]
    fn test_part_one_two_squares_c() {
        let result = part_one(
            "#...#..\n\
            .......\n\
            ..#...#\n\
            .......\n\
            #...#..\n\
            .......\n\
            ..#...#",
        );
        assert_eq!(result, Some(2));
    }

    #[test]
    fn test_part_one_two_squares_d() {
        let result = part_one(
            ".##..\n\
            .##.#\n\
            .....\n\
            #.##.\n\
            ..##.",
        );
        assert_eq!(result, Some(2));
    }

    #[test]
    fn test_part_one_five_squares() {
        let result = part_one(
            "#.#.#\n\
            .....\n\
            #.#.#\n\
            .....\n\
            #.#.#",
        );
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_part_one_thirty_squares() {
        let result = part_one(
            "#####\n\
            #####\n\
            #####\n\
            #####\n\
            #####",
        );
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_two_one_square_a() {
        let result = part_two(
            "#...#\n\
            .....\n\
            .....\n\
            .....\n\
            #...#",
        );
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_two_one_square_b() {
        let result = part_two(
            ".#...\n\
            ....#\n\
            .....\n\
            #....\n\
            ...#.",
        );
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_two_one_square_c() {
        let result = part_two(
            "..#..\n\
            .....\n\
            #...#\n\
            .....\n\
            ..#..",
        );
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_two_one_square_d() {
        let result = part_two(
            "....#..\n\
            .......\n\
            #......\n\
            .......\n\
            ......#\n\
            .......\n\
            ..#....",
        );
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_two_six_squares_a() {
        let result = part_two(
            "#..#..#\n\
            .......\n\
            .......\n\
            #..#..#\n\
            .......\n\
            .......\n\
            #..#..#",
        );
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two_six_squares_b() {
        let result = part_two(
            "..#....\n\
            ....#..\n\
            .#....#\n\
            ...#...\n\
            #....#.\n\
            ..#....\n\
            ....#..",
        );
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two_five_squares() {
        let result = part_two(
            "#.###\n\
            .##.#\n\
            ##.##\n\
            .#.#.\n\
            .##.#",
        );
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_part_two_one_hundred_ninety_six_squares() {
        let result = part_two(
            "#######\n\
            #######\n\
            #######\n\
            #######\n\
            #######\n\
            #######\n\
            #######",
        );
        assert_eq!(result, Some(196));
    }
}
