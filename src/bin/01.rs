use itertools::Itertools;
use std::cmp::Ordering;

advent_of_code::solution!(1);

#[derive(Default, Copy, Clone, Debug)]
struct Entry {
    number: u64,
    count: usize,
}

#[allow(dead_code)]
fn calc_product_safe(input: &str, order: Ordering) -> u64 {
    let mut top3: [Option<Entry>; 3] = [None; 3];

    let mut numbers = input
        .trim()
        .lines()
        .filter_map(|line| line.parse::<u64>().ok())
        .sorted();

    let mut run: Entry = Entry {
        number: numbers.next().unwrap_or(0),
        count: 1,
    };

    for number in numbers {
        if run.number == number {
            run.count += 1;
        } else {
            if top3[0].is_none_or(|top| run.count.cmp(&top.count) == order) {
                top3[0] = Some(run);

                top3.sort_by(|a, b| match (a, b) {
                    (None, _) => Ordering::Less,
                    (_, None) => Ordering::Greater,
                    (Some(a), Some(b)) => {
                        if order == Ordering::Less {
                            b.count.cmp(&a.count)
                        } else {
                            a.count.cmp(&b.count)
                        }
                    }
                });
            }

            run = Entry { number, count: 1 }
        }
    }

    if top3[0].is_none_or(|top| run.count.cmp(&top.count) == order) {
        top3 = [top3[1], top3[2], Some(run)];
    }

    top3.iter().map(|e| e.map_or(1, |e| e.number)).product()
}

#[allow(dead_code)]
/// This version assumes the max value of the input and the max count
fn calc_product_membound(input: &str, order: Ordering) -> u64 {
    let mut counts = [0usize; 1000];

    for line in input.trim().lines() {
        if let Ok(number) = line.parse::<usize>()
            && number < counts.len()
        {
            counts[number] += 1;
        }
    }

    let mut top3: [Option<Entry>; 3] = [None; 3];

    for (number, &count) in counts.iter().enumerate() {
        if count > 0 && top3[0].is_none_or(|top| count.cmp(&top.count) == order) {
            top3[0] = Some(Entry {
                number: u64::try_from(number).unwrap_or_default(),
                count,
            });

            top3.sort_by(|a, b| match (a, b) {
                (None, _) => Ordering::Less,
                (_, None) => Ordering::Greater,
                (Some(a), Some(b)) => {
                    if order == Ordering::Less {
                        b.count.cmp(&a.count)
                    } else {
                        a.count.cmp(&b.count)
                    }
                }
            });
        }
    }

    top3.iter().map(|e| e.map_or(1, |e| e.number)).product()
}

#[must_use]
pub fn part_one(input: &str) -> Option<u64> {
    Some(calc_product_membound(input, Ordering::Greater))
}

#[must_use]
pub fn part_two(input: &str) -> Option<u64> {
    Some(calc_product_membound(input, Ordering::Less))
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
