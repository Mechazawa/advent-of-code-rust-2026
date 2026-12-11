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
            start: (lines[1] as &str).parse::<usize>().map_err(|_| "Password start not parseable")?,
            size: (lines[2] as &str).parse::<usize>().map_err(|_| "Password size not parseable")?,
        })
    }
}

pub fn part_one(input: &str) -> Option<String> {
    let input = Input::from_str(input).ok()?;

    let mut expanded = input.seed.clone();
    let mut pos = 0;
    let mut width = 1;

    while expanded.len() < (input.size + input.start) {
        expanded.push_str(
            &expanded[pos..(pos+width)].chars().rev().collect::<String>()
        );

        pos += 1;
        width += 1;
    }

    Some(expanded[input.start-1..(input.start+input.size-1)].to_owned())
}

pub fn part_two(input: &str) -> Option<String> {
    None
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
