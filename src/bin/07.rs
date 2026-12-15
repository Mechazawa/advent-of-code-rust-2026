use good_lp::{Constraint, ProblemVariables, Solution, SolverModel, Variable, constraint, microlp};
use std::collections::HashMap;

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
                let oe = self.0.get(entry.name);
                let oa = self.0.get(a);
                let ob = self.0.get(b);

                if let Some((ax, ay)) = oa
                    && let Some((bx, by)) = ob
                {
                    let (x, y) = (ax.midpoint(*bx), ay.midpoint(*by));

                    self.0.insert(entry.name.to_owned(), (x, y));

                    Ok(())
                } else if let Some((ox, oy)) = oa.or(ob)
                    && let Some((ex, ey)) = oe
                {
                    let key = if oa.is_none() { a } else { b };
                    let (x, y) = (
                        (ex * 2).checked_sub(*ox).ok_or("out of range")?,
                        (ey * 2).checked_sub(*oy).ok_or("out of range")?,
                    );

                    self.0.insert(key.to_owned(), (x, y));

                    Ok(())
                } else {
                    Err("Neither between point or other point is known yet")
                }
            }
        }
    }

    fn get(&self, key: &str) -> Option<(usize, usize)> {
        self.0.get(key).copied()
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
    let mut variables = ProblemVariables::new();
    let mut points: HashMap<&str, (Variable, Variable)> = HashMap::new();
    let mut point = |name| {
        *points
            .entry(name)
            .or_insert_with(|| (variables.add_variable(), variables.add_variable()))
    };

    let constraints: Vec<Constraint> = input
        .lines()
        .filter_map(|line| Entry::try_from(line).ok())
        .flat_map(|entry| {
            let (x, y) = point(entry.name);

            match entry.location {
                Location::Point(px, py) => {
                    let (px, py) = (px as f64, py as f64);

                    [constraint!(x == px), constraint!(y == py)]
                }
                Location::Translate(dx, dy, origin) => {
                    let ((ox, oy), dx, dy) = (point(origin), dx as f64, dy as f64);

                    [constraint!(x == ox + dx), constraint!(y == oy + dy)]
                }
                Location::Between(a, b) => {
                    let ((ax, ay), (bx, by)) = (point(a), point(b));

                    [
                        constraint!(2. * x == ax + bx),
                        constraint!(2. * y == ay + by),
                    ]
                }
            }
        })
        .collect();

    let (x, y) = *points.get("X")?;

    // Names the instructions leave free get arbitrary values, but X is fully determined.
    let solution = variables
        .minimise(0.)
        .using(microlp)
        .with_all(constraints)
        .solve()
        .ok()?;

    Some(format!(
        "{},{}",
        solution.value(x).round(),
        solution.value(y).round()
    ))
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
