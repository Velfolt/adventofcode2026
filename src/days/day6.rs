use std::collections::{HashMap, HashSet};

use aoc::{AdventOfCodeIteratorUtils, read_to_string_trimmed};
use itertools::{Itertools, izip};
use petgraph::{algo::dijkstra, graph::UnGraph};

use crate::days::{AocDay, Day6};

const INF: usize = 10000000;

impl AocDay<usize> for Day6 {
    fn part1() -> Result<usize, ()> {
        let input = read_to_string_trimmed("inputs/day6.txt");

        let connections = input
            .split("\n")
            .map(|line| line.split("-").collect_vec())
            .map(|connection| {
                (
                    connection[0].parse::<u32>().unwrap(),
                    connection[1].split(",").map(|n| n.parse::<u32>().unwrap()),
                )
            })
            .flat_map(|(from, to)| to.map(|end| (from, end)).collect_vec())
            .collect_vec();

        let g = UnGraph::<u32, ()>::from_edges(connections.iter());

        let (_, (_, center)) = g
            .node_indices()
            .filter(|&node| g.edges(node).count() == 2)
            .flat_map(|diagonal| {
                g.node_indices()
                    .filter(|&node| g.edges(node).count() == 4)
                    .map(|node| {
                        let shortest_path = dijkstra(&g, diagonal, Some(node), |_| 1);
                        (*shortest_path.get(&node).unwrap(), node)
                    })
                    //.println()
                    .collect_vec()
            })
            .sorted()
            .dedup_with_count()
            .filter(|(count, _)| *count == 4)
            .nth(0)
            .unwrap();

        Ok(center.index())
    }

    fn part2() -> Result<usize, ()> {
        Ok(0)
    }
}
