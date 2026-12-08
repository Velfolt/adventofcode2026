use std::collections::{HashMap, HashSet};

use aoc::{AdventOfCodeIteratorUtils, read_to_string_trimmed};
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
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";

        let buttons = parse_buttons(&input);

        let k = (0..10000)
            .println()
            .filter(|n| {
                // inverse buttons?
                // append -> remove 9
                // mul 9 -> div 9
                // div 2 -> mul 2
                // 1->9 -> 9->1
                // oct -> dec
                // bksp -> restore

                // gå från n till 0

                // let mut res = *n;

                // for button in &buttons {
                //     let last_res = res;
                //     match button {
                //         Button::Append(n) => {
                //             let mut owned = res.to_string();
                //             owned.push_str(&n.to_string());
                //             res = owned.parse().unwrap();
                //         }
                //         Button::Mul(m) => res *= m,
                //         Button::Div(d) => res /= d,
                //         Button::Replace(f, r) => {
                //             res = res
                //                 .to_string()
                //                 .replace(&f.to_string(), &r.to_string())
                //                 .parse()
                //                 .unwrap()
                //         }
                //         Button::Oct => res = format!("{res:o}").parse().unwrap(),
                //         Button::Bksp => {
                //             let mut owned = res.to_string();
                //             owned.pop();
                //             res = owned.parse().unwrap_or(0);
                //         }
                //     }
                //     if res > 9999 {
                //         res = last_res;
                //     }
                // }
                let history = vec![];
                button_inverse(vec![*n], 0, &buttons, history).is_some()
            })
            .println()
            .sum();

        Ok(k)
    }
}

fn button_inverse(
    candidates: Vec<usize>,
    y: usize,
    buttons: &Vec<Button>,
    history: Vec<usize>,
) -> Option<usize> {
    //println!("button_inverse {:?} {y} {:?}", candidates, history);

    if y == 6 {
        return None;
    }

    // if n > 9999 {
    //     return None;
    // }

    if candidates.is_empty() {
        return None;
    }

    if candidates.contains(&0) {
        return Some(0);
    }

    for n in candidates {
        let candidates = buttons
            .iter()
            .flat_map(|button| {
                match button {
                    Button::Append(nn) => {
                        let mut owned = n.to_string();
                        if owned.ends_with(&nn.to_string()) {
                            owned.pop();
                            vec![Some(owned.parse().unwrap_or(0))]
                        } else {
                            vec![None]
                        }
                    }
                    Button::Mul(m) => {
                        if n > *m {
                            vec![Some(n / *m)]
                        } else {
                            vec![None]
                        }
                    }
                    Button::Div(d) => vec![Some(n * d)],
                    Button::Replace(f, r) => {
                        let owned = n.to_string();
                        if owned.contains(&r.to_string()) {
                            vec![Some(
                                n.to_string()
                                    .replace(&r.to_string(), &f.to_string())
                                    .parse()
                                    .unwrap(),
                            )]
                        } else {
                            vec![None]
                        }
                    }
                    Button::Oct => {
                        let owned = n.to_string();
                        if owned.contains("8") || owned.contains("9") {
                            vec![None]
                        } else {
                            vec![Some(usize::from_str_radix(&n.to_string(), 8).unwrap())]
                        }
                    }
                    Button::Bksp => {
                        // let mut owned = n.to_string();
                        // owned.pop();
                        // owned.parse().unwrap_or(0)

                        (0..10)
                            .map(|x| {
                                let mut owned = n.to_string();
                                owned.push_str(&x.to_string());
                                Some(owned.parse().unwrap())
                            })
                            .collect_vec()
                    }
                }
            })
            .filter_map(|next| {
                if next.is_some_and(|next| next != n && next < 10000) {
                    next
                } else {
                    None
                }
            })
            .filter(|next| !history.contains(next))
            .collect_vec();

        let mut new_history = history.clone();
        new_history.push(n);

        //println!("candidates {candidates:?} history {new_history:?}");
        for x in candidates {
            if let Some(0) = button_inverse(vec![x], y + 1, buttons, new_history.clone()) {
                return Some(0);
            }
        }
    }

    None
    //button_inverse(new_candidates, n + 1, buttons, new_history)
}

fn buttona(n: usize, goal: usize, buttons: &Vec<Button>, history: HashSet<usize>) -> Option<usize> {
    //println!("buttona {n} {history:?}");

    if n == goal {
        return Some(n);
    }

    if n > 9999 {
        return None;
    }

    let candidates = buttons
        .iter()
        .map(|button| {
            let next = match button {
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
            };
            next
        })
        .filter(|next| *next != n && *next != 0)
        .sorted();

    for next in candidates {
        if next < 10000 {
            if history.contains(&next) {
                continue;
            }
            let mut new_history = history.clone();
            new_history.insert(next);

            // println!("button {button:?} {next}");
            if let Some(_) = buttona(next, goal, buttons, new_history) {
                return Some(goal);
            }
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
