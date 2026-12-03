advent_of_code::solution!(3);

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
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
