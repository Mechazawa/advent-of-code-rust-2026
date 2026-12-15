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
            _ => Err(()),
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

        while SEQUENCE
            .get(self.0 % SEQUENCE.len())
            .is_some_and(|cur| cur != waypoint)
        {
            self.0 += 1;
        }

        self.0 - old_pos
    }
}

#[must_use]
pub fn part_one(input: &str) -> Option<usize> {
    let mut robot = Robot(0);
    let mut steps = 0;
    let waypoints = input.chars().filter_map(|c| Waypoint::try_from(c).ok());

    for waypoint in waypoints {
        steps += robot.execute(&waypoint);
    }

    Some(steps)
}

#[must_use]
pub fn part_two(input: &str) -> Option<usize> {
    let mut steps = 0;
    let waypoints = input
        .chars()
        .filter_map(|c| Waypoint::try_from(c).ok())
        .collect::<Vec<_>>();

    let mut distance = SEQUENCE.len();

    // todo genreate this programatically
    let optimal_order = [
        Waypoint::Red,
        Waypoint::Violet,
        Waypoint::Blue,
        Waypoint::Green,
        Waypoint::Yellow,
        Waypoint::Orange,
    ];

    for step in optimal_order {
        let count = waypoints.iter().filter(|cur| **cur == step).count();

        if count > 0 {
            steps += distance + ((count - 1) * SEQUENCE.len());
            distance = SEQUENCE.len() - 1;
        } else {
            distance -= 1;
        }
    }

    Some(steps)
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn test_part_two_a() {
        let result = part_two("rybryb");
        assert_eq!(result, Some(32));
    }

    #[test]
    fn test_part_two_b() {
        let result = part_two("vrvbvg");
        assert_eq!(result, Some(33));
    }

    #[test]
    fn test_part_two_c() {
        let result = part_two("groovyyoyo");
        assert_eq!(result, Some(55));
    }

    #[test]
    fn test_part_two_d() {
        let result = part_two("roygbvroygbvroygbv");
        assert_eq!(result, Some(103));
    }
}
