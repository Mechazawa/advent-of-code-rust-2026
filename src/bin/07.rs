use itertools::Itertools;
use std::collections::{HashMap, HashSet};

advent_of_code::solution!(7);

#[derive(Debug, Eq, PartialEq, Hash)]
enum Location<'a> {
    Point(usize, usize),
    Translate(isize, isize, &'a str),
    Between(&'a str, &'a str),
}

impl<'a> TryFrom<&'a str> for Location<'a> {
    type Error = &'static str;

    fn try_from(s: &'a str) -> Result<Self, Self::Error> {
        if let Some((x, y)) = s.strip_prefix("at ").and_then(|s| s.split_once(",")) {
            Ok(Self::Point(
                x.parse().map_err(|_| "invalid point")?,
                y.parse().map_err(|_| "invalid point")?,
            ))
        } else if let Some((a, b)) = s
            .strip_prefix("between ")
            .and_then(|s| s.split_once(" and "))
        {
            Ok(Self::Between(a, b))
        } else if let Some((point, origin)) = s.split_once(" from ")
            && let Some((x, y)) = point.split_once(",")
        {
            Ok(Self::Translate(
                x.parse().map_err(|_| "invalid point")?,
                y.parse().map_err(|_| "invalid point")?,
                origin,
            ))
        } else {
            Err("Unknown input")
        }
    }
}

#[derive(Debug, Eq, PartialEq, Hash)]
struct Entry<'a> {
    name: &'a str,
    location: Location<'a>,
}

impl<'a> TryFrom<&'a str> for Entry<'a> {
    type Error = &'static str;

    fn try_from(s: &'a str) -> Result<Self, Self::Error> {
        let (name, location) = s.split_once(" is ").ok_or("Missing parts")?;

        Ok(Self {
            name,
            location: location.try_into()?,
        })
    }
}

#[derive(Debug, Default)]
struct Grid(HashMap<String, (usize, usize)>);

impl Grid {
    fn new() -> Self {
        Self(HashMap::new())
    }

    fn insert(&mut self, entry: &Entry<'_>) -> Result<(), &'static str> {
        match entry.location {
            Location::Point(x, y) => {
                self.0.insert(entry.name.to_owned(), (x, y));

                Ok(())
            }
            Location::Translate(x, y, origin) => {
                if let Some((ox, oy)) = self.0.get(origin) {
                    let (x, y) = (
                        ox.checked_add_signed(x).ok_or("x out of range")?,
                        oy.checked_add_signed(y).ok_or("y out of range")?,
                    );

                    self.0.insert(entry.name.to_owned(), (x, y));

                    Ok(())
                } else if let Some((nx, ny)) = self.0.get(entry.name) {
                    let (x, y) = (
                        nx.checked_sub_signed(x).ok_or("x out of range")?,
                        ny.checked_sub_signed(y).ok_or("y out of range")?,
                    );

                    self.0.insert(origin.to_owned(), (x, y));

                    Ok(())
                } else {
                    Err("Neither point is known yet")
                }
            }
            Location::Between(a, b) => {
                let (ax, ay) = self.0.get(a).ok_or("Unable to find point a")?;
                let (bx, by) = self.0.get(b).ok_or("Unable to find point b")?;

                let (x, y) = (ax.midpoint(*bx), ay.midpoint(*by));

                self.0.insert(entry.name.to_owned(), (x, y));

                Ok(())
            }
        }
    }

    fn get(&self, key: &str) -> Option<(usize, usize)> {
        self.0.get(key).copied()
    }

    fn bbox(&self) -> ((usize, usize), (usize, usize)) {
        let (x_min, x_max) = self
            .0
            .values()
            .map(|&(x, _)| x)
            .minmax()
            .into_option()
            .unwrap_or((0, 0));

        let (y_min, y_max) = self
            .0
            .values()
            .map(|&(_, y)| y)
            .minmax()
            .into_option()
            .unwrap_or((0, 0));

        (
            (x_min, y_min),
            (x_max, y_max),
        )
    }
}

pub fn part_one(input: &str) -> Option<String> {
    let mut grid = Grid::new();
    let mut entries = input
        .lines()
        .map(Entry::try_from)
        .filter_map(Result::ok)
        .collect::<Vec<Entry>>();

    while !entries.is_empty() {
        entries = entries
            .drain(..)
            .filter(|e| grid.insert(e).is_err())
            .collect();

        if let Some((x, y)) = grid.get("SHOVEL") {
            return Some(format!("{},{}", x, y).to_string());
        }
    }

    None
}

pub fn part_two(input: &str) -> Option<String> {
    let mut grid = Grid::new();
    let mut entries = input
        .lines()
        .map(Entry::try_from)
        .filter_map(Result::ok)
        .collect::<Vec<Entry>>();

    loop {
        let before = entries.len();

        entries = entries
            .drain(..)
            .filter(|e| grid.insert(e).is_err())
            .collect();

        if entries.is_empty() || entries.len() == before {
            break;
        }
    }

    // One character per 40 units keeps the plot within a terminal.
    const SCALE: usize = 40;

    let ((x_min, y_min), (x_max, y_max)) = grid.bbox();
    let cells: HashSet<(usize, usize)> = grid
        .0
        .values()
        .map(|&(x, y)| ((x - x_min) / SCALE, (y - y_min) / SCALE))
        .collect();

    for row in 0..=(y_max - y_min) / SCALE {
        let line: String = (0..=(x_max - x_min) / SCALE)
            .map(|col| if cells.contains(&(col, row)) { '#' } else { ' ' })
            .collect();

        println!("{line}");
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("10185,13797".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
