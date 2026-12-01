use std::collections::BTreeMap;

advent_of_code::solution!(1);

struct Entry {
    number: u64,
    count: usize,
}

fn build_counts(input: &str) -> Vec<Entry> {
    let mut map = BTreeMap::<u64, usize>::new();

    for number in input.split('\n') {
        if let Ok(number) = number.parse() {
            map.insert(number, map.get(&number).unwrap_or(&0) + 1);
        }
    }

    let mut counts = Vec::with_capacity(map.len());

    for (number, count) in map {
        counts.push(Entry{number, count});
    }

    counts
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut counts = build_counts(input);

    counts.sort_by(|a, b| b.count.cmp(&a.count));

    Some(counts.iter().take(3).map(|entry| entry.number).product())
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut counts = build_counts(input);

    counts.sort_by(|a, b| a.count.cmp(&b.count));

    Some(counts.iter().take(3).map(|entry| entry.number).product())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
