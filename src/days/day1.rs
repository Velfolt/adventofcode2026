use itertools::Itertools;
use std::fs::read_to_string;

use crate::days::{AocDay, Day1};

impl AocDay for Day1 {
    fn part1() {
        let input = read_to_string("inputs/day1.txt").unwrap();

        let mut frequency: Vec<_> = input
            .trim()
            .split("\n")
            .map(|x| x.parse::<i64>().unwrap())
            .sorted()
            .dedup_with_count()
            .collect();

        frequency.sort();

        let most_common: i64 = frequency
            .iter()
            .rev()
            .take(3)
            .map(|(_, x)| x)
            .product::<i64>();

        println!("{most_common:?}");
    }

    fn part2() {
        let input = read_to_string("inputs/day1.txt").unwrap();

        let mut frequency: Vec<_> = input
            .trim()
            .split("\n")
            .map(|x| x.parse::<i64>().unwrap())
            .sorted()
            .dedup_with_count()
            .collect();

        frequency.sort();

        let least_common: i64 = frequency.iter().take(3).map(|(_, x)| x).product::<i64>();

        println!("{least_common:?}");
    }
}
