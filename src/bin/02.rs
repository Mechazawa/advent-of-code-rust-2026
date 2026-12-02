advent_of_code::solution!(2);

#[derive(Debug, Eq, PartialEq, Copy, Clone)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for Waypoint {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            _ => Err(())
        }
    }
}

const SEQUENCE: [Waypoint; 6] = [
    Waypoint::Red,
    Waypoint::Orange,
    Waypoint::Yellow,
    Waypoint::Green,
    Waypoint::Blue,
    Waypoint::Violet,
];

#[derive(Debug, Default)]
struct Robot(usize);

impl Robot {
    fn execute(&mut self, waypoint: &Waypoint) -> usize {
        let old_pos = self.0;

        self.0 += 1;

        while SEQUENCE.get(self.0 % SEQUENCE.len()).is_some_and(|cur| cur != waypoint) {
            self.0 += 1;
        }

        self.0 - old_pos
    }
}

pub fn part_one(input: &str) -> Option<usize> {
    let mut robot = Robot(0);
    let mut steps = 0;
    let waypoints = input.chars().filter_map(|c| Waypoint::try_from(c).ok());

    for waypoint in waypoints {
        steps += robot.execute(&waypoint);
    }

    Some(steps)
}

pub fn part_two(input: &str) -> Option<usize> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }

    #[test]
    fn test_part_one_a() {
        let result = part_one("obbvb");
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_one_b() {
        let result = part_one("roygbv");
        assert_eq!(result, Some(11));
    }

    #[test]
    fn test_part_one_c() {
        let result = part_one("vbgyor");
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_one_d() {
        let result = part_one("vvvvvv");
        assert_eq!(result, Some(35));
    }
}
