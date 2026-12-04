advent_of_code::solution!(4);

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
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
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
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
