use itertools::Itertools;
use std::cmp::Ordering;

advent_of_code::solution!(1);

#[derive(Default, Copy, Clone, Debug)]
struct Entry {
    number: u64,
    count: usize,
}

fn calc_product(input: &str, order: Ordering) -> u64 {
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
        if run.number != number {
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
        } else {
            run.count += 1;
        }
    }

    if top3[0].is_none_or(|top| run.count.cmp(&top.count) == order) {
        top3 = [top3[1], top3[2], Some(run)];
    }

    top3.iter().map(|e| e.map_or(1, |e| e.number)).product()
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(calc_product(input, Ordering::Greater))
}

pub fn part_two(input: &str) -> Option<u64> {
    Some(calc_product(input, Ordering::Less))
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
