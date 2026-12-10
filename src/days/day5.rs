use std::collections::{HashSet, VecDeque};

use aoc::read_to_string_trimmed;
use itertools::{Itertools, repeat_n};

use crate::days::{AocDay, Day5};

#[derive(Debug)]
enum Button {
    Append(usize),
    Mul(usize),
    Div(usize),
    Replace(usize, usize),
    Oct,
    Bksp,
}

impl AocDay<usize> for Day5 {
    fn part1() -> Result<usize, ()> {
        let input = read_to_string_trimmed("inputs/day5.txt");

        let buttons = parse_buttons(&input);

        let sum_of_numbers = repeat_n(buttons.iter(), 3)
            .multi_cartesian_product()
            .chain(repeat_n(buttons.iter(), 2).multi_cartesian_product())
            .chain(repeat_n(buttons.iter(), 1).multi_cartesian_product())
            //.println()
            .map(|combination| {
                let mut res = 0;
                for button in combination {
                    match button {
                        Button::Append(n) => {
                            let mut owned = res.to_string();
                            owned.push_str(&n.to_string());
                            res = owned.parse().unwrap();
                        }
                        Button::Mul(m) => res *= m,
                        Button::Div(d) => res /= d,
                        Button::Replace(f, r) => {
                            res = res
                                .to_string()
                                .replace(&f.to_string(), &r.to_string())
                                .parse()
                                .unwrap()
                        }
                        Button::Oct => res = format!("{res:o}").parse().unwrap(),
                        Button::Bksp => {
                            let mut owned = res.to_string();
                            owned.pop();
                            res = owned.parse().unwrap_or(0);
                        }
                    }
                }
                res
            })
            //.println()
            .sorted()
            .dedup()
            .sum();

        Ok(sum_of_numbers)
    }

    fn part2() -> Result<usize, ()> {
        let input = read_to_string_trimmed("inputs/day5.txt");
        //let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";

        let buttons = parse_buttons(&input);

        let k = (0..10000)
            .filter(|n| button_bfs(*n, &buttons).is_some())
            .sum();

        Ok(k)
    }
}

fn button_bfs(goal: usize, buttons: &Vec<Button>) -> Option<usize> {
    let mut queue = VecDeque::from([0]);
    let mut visited = HashSet::new();

    while let Some(n) = queue.pop_front() {
        if n == goal {
            return Some(n);
        }

        visited.insert(n);

        let candidates = buttons
            .iter()
            .map(|button| match button {
                Button::Append(nn) => {
                    let mut owned = n.to_string();
                    owned.push_str(&nn.to_string());
                    owned.parse().unwrap()
                }
                Button::Mul(m) => n * m,
                Button::Div(d) => n / d,
                Button::Replace(f, r) => n
                    .to_string()
                    .replace(&f.to_string(), &r.to_string())
                    .parse()
                    .unwrap(),
                Button::Oct => format!("{n:o}").parse().unwrap(),
                Button::Bksp => {
                    let mut owned = n.to_string();
                    owned.pop();
                    owned.parse().unwrap_or(0)
                }
            })
            .filter(|next| *next < 10000)
            .filter(|next| !visited.contains(next))
            .sorted()
            .collect_vec();

        for next in candidates {
            visited.insert(next);
            queue.push_back(next);
        }
    }

    None
}

fn parse_buttons(input: &str) -> Vec<Button> {
    let buttons = input
        .split(" ")
        .map(|button| match button {
            x if x.contains("*") => Button::Mul(x[2..3].parse().unwrap()),
            x if x.contains("/") => Button::Div(x[2..3].parse().unwrap()),
            x if x.contains("->") => {
                Button::Replace(x[1..2].parse().unwrap(), x[4..5].parse().unwrap())
            }
            "[oct]" => Button::Oct,
            "[bksp]" => Button::Bksp,
            x => Button::Append(x[1..2].parse().unwrap()),
        })
        .collect_vec();
    buttons
}
