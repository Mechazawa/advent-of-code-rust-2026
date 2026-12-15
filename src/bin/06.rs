use itertools::Itertools;
use std::collections::{BTreeMap, BTreeSet};

advent_of_code::solution!(6);

#[derive(Debug, Default)]
struct LightsBuilder(BTreeMap<usize, BTreeSet<usize>>);

impl LightsBuilder {
    fn new() -> Self {
        Default::default()
    }

    fn connect(&mut self, from: usize, to: usize) {
        self.0.entry(from).or_default().insert(to);
        self.0.entry(to).or_default().insert(from);
    }

    fn parse(&mut self, str: &str) -> Result<(), String> {
        if let Some((from, right)) = str.split_once("-") {
            let from = from.parse::<usize>().map_err(|e| e.to_string())?;

            for to in right.split(',') {
                let to = to.parse::<usize>().map_err(|e| e.to_string())?;

                self.connect(from, to);
            }

            Ok(())
        } else {
            Err(format!("Cannot parse input: {}", str))
        }
    }

    fn build(self) -> Lights {
        let mut corners = vec![];

        for idx in self.0.keys() {
            let count = self.0.get(idx).map_or_default(|x| x.len());

            if count == 2 {
                corners.push(*idx);
            }
        }

        Lights {
            graph: self.0,
            corners,
        }
    }
}

#[derive(Debug, Default)]
struct Lights {
    graph: BTreeMap<usize, BTreeSet<usize>>,
    corners: Vec<usize>,
}

impl Lights {
    fn edges(&self, origin: usize) -> Result<Vec<Vec<usize>>, &'static str> {
        // walk both edges to find the other corners to get dimensions
        let mut paths = vec![];

        for node in self.graph.get(&origin).ok_or("Origin not in graph")? {
            let mut path: Vec<usize> = vec![origin, *node];

            'search: while !self.corners.contains(path.last().unwrap()) {
                let candidates = self.graph.get(path.last().unwrap()).ok_or("Missing node")?;

                for candidate in candidates {
                    if candidate == path.iter().nth_back(1).unwrap() {
                        continue;
                    }

                    let count = self.graph.get(candidate).ok_or("Missing node")?.len();

                    if count == 2 {
                        path.push(*candidate);
                        break 'search;
                    } else if count == 3 {
                        path.push(*candidate);
                        continue 'search;
                    }
                }

                Err("No candidate was a valid edge or corner")?;
            }

            paths.push(path);
        }

        Ok(paths)
    }

    fn walk_across(&self, from: usize) -> Result<Vec<usize>, &'static str> {
        let neighbors = self.graph.get(&from).ok_or("From not in graph")?;

        if neighbors.len() != 3 {
            Err("From is not an edge")?
        }

        let edge_neighbors = neighbors
            .iter()
            .filter(|idx| {
                self.graph
                    .get(idx)
                    .map(|nodes| nodes.len() <= 3)
                    .unwrap_or(false)
            })
            .collect::<Vec<_>>();

        if edge_neighbors.len() != 2 {
            Err("Wrong number of neighbors")?
        }

        let mut paths: [Vec<usize>; 3] = [
            vec![*edge_neighbors[0]],
            vec![
                from,
                *neighbors
                    .iter()
                    .find(|idx| self.graph.get(idx).unwrap().len() > 3)
                    .ok_or("Can't find first in path")?,
            ],
            vec![*edge_neighbors[1]],
        ];

        while self.graph.get(paths[1].last().unwrap()).unwrap().len() != 3 {
            let mut middle_neighbors = self
                .graph
                .get(&paths[1].last().unwrap())
                .unwrap()
                .iter()
                .filter(|idx| *idx != paths[1].iter().nth_back(1).unwrap())
                .collect::<BTreeSet<_>>();

            for n in [0, 2] {
                let idx = self
                    .graph
                    .get(&paths[n].last().unwrap())
                    .unwrap()
                    .iter()
                    .find(|x| middle_neighbors.contains(x))
                    .ok_or("Can't find second from path")?;

                middle_neighbors.remove(idx);

                paths[n].push(*idx);
            }

            if middle_neighbors.len() != 1 {
                Err("Wrong number of neighbors")?
            }

            paths[1].push(**middle_neighbors.first().unwrap());
        }

        Ok(std::mem::take(&mut paths[1]))
    }

    fn middle(self) -> Result<usize, &'static str> {
        // Take a random corner
        let origin = self.corners.first().ok_or("No corners")?;

        // walk both edges to find the other corners to get dimensions
        let edges = self.edges(*origin)?;
        let mut seen = BTreeSet::new();

        for edge in edges {
            let edge_center = edge.get(edge.len() / 2).unwrap();

            for node in self.walk_across(*edge_center)? {
                if seen.contains(&node) {
                    return Ok(node);
                }

                seen.insert(node);
            }
        }

        Err("No middle found")
    }

    fn to_grid(&self) -> Result<Vec<Vec<usize>>, &'static str> {
        let mut grid: Vec<Vec<usize>> = Vec::new();
        let origin = self.corners.first().ok_or("No corners")?;
        let mut edges = self.edges(*origin)?;

        // todo clean this up this setup is kinda shit
        grid.push(std::mem::take(&mut edges[0]));

        let mut rows = std::mem::take(&mut edges[1]);

        let end_corner = rows.pop().unwrap();

        for start_node in &rows[1..] {
            grid.push(self.walk_across(*start_node)?);
        }

        let last_edge = self
            .edges(end_corner)?
            .iter()
            .find(|path| path[1] != *rows.last().unwrap())
            .ok_or("Can't find last edge")?
            .clone(); // todo remove useless clone

        grid.push(last_edge);

        Ok(grid)
    }
}

pub fn part_one(input: &str) -> Option<usize> {
    let mut builder = LightsBuilder::new();

    // todo remove unwrap and give proper error
    input.lines().for_each(|line| builder.parse(line).unwrap());

    Some(builder.build().middle().unwrap())
}

pub fn part_two(input: &str) -> Option<usize> {
    let mut builder = LightsBuilder::new();

    // todo remove unwrap and give proper error
    input.lines().for_each(|line| builder.parse(line).unwrap());

    let grid = builder.build().to_grid().unwrap();
    let height = grid.len();
    let width = grid.first().unwrap().len();
    let inverse = grid
        .iter()
        .enumerate()
        .flat_map(|(y, row)| row.iter().enumerate().map(move |(x, v)| (*v, (x, y))))
        .collect::<BTreeMap<_, _>>();

    println!("size => ({}, {})", height, width);
    println!("1 => {:?}", inverse.get(&1));
    println!("2 => {:?}", inverse.get(&2));
    println!("3 => {:?}", inverse.get(&3));

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
