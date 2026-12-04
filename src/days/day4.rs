use std::{collections::HashMap, fs::read_to_string};

use aoc::read_to_string_trimmed;

use crate::days::{AocDay, Day4};

impl AocDay<usize> for Day4 {
    fn part1() -> Result<usize, ()> {
        let input = read_to_string_trimmed("inputs/day4.txt");

        instructions(&input)
    }

    fn part2() -> Result<usize, ()> {
        let input = read_to_string_trimmed("inputs/day4.txt").replace("\n", "");

        instructions(&input)
    }
}

fn instructions(input: &str) -> Result<usize, ()> {
    let instructions = input
        .split("\n")
        .map(|line| {
            'outerloop: for i in 1..line.len() + 1 {
                let proposed = &line[0..i];
                let cycled = proposed
                    .chars()
                    .cycle()
                    .take(line.len())
                    .collect::<String>();

                let mut changes = HashMap::new();

                for y in 0..line.len() {
                    match (&cycled[y..y + 1], &line[y..y + 1]) {
                        ("?", "?") => {}                               // match any -> LEAVE UNSET
                        ("r" | "o" | "y" | "g" | "b" | "v", "?") => {} // match any -> OK
                        ("?", c @ ("r" | "o" | "y" | "g" | "b" | "v")) => {
                            changes.entry(y % i).insert_entry(c.chars().nth(0).unwrap());
                        }
                        (a, b) if a == b => {} // same char -> LEAVE UNSET
                        _ => continue 'outerloop,
                    }
                }

                let cycled_with_changes = proposed
                    .chars()
                    .enumerate()
                    .map(|(i, c)| *changes.get(&i).unwrap_or(&c))
                    .cycle()
                    .take(line.len())
                    .collect::<String>();

                for y in 0..line.len() {
                    match (&cycled_with_changes[y..y + 1], &line[y..y + 1]) {
                        ("?", "?") => {}                               // match any -> OK
                        ("r" | "o" | "y" | "g" | "b" | "v", "?") => {} // match any -> OK
                        ("?", "r" | "o" | "y" | "g" | "b" | "v") => {}
                        (a, b) if a == b => {} // same char -> OK
                        _ => continue 'outerloop,
                    }
                }

                return i;
            }

            unreachable!()
        })
        .sum();

    Ok(instructions)
}
