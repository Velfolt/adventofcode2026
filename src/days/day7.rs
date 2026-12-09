use std::{
    collections::{HashMap, VecDeque},
    ops::{Deref, Index},
};

use aoc::{AdventOfCodeIteratorUtils, read_to_string_trimmed};
use itertools::Itertools;
use regex::regex;
use z3::{
    Solver,
    ast::{Int, Real},
};

use crate::days::{AocDay, Day7, day7::MapInstruction::Coordinate};

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
enum MapInstruction<'a> {
    Coordinate((i64, i64)),
    Offset((i64, i64), &'a str),
    Between(&'a str, &'a str),
}

impl AocDay<(i64, i64)> for Day7 {
    fn part1() -> Result<(i64, i64), ()> {
        let input = read_to_string_trimmed("inputs/day7.txt");

        let mut coordinates = HashMap::new();

        input
            .split("\n")
            .map(|line| {
                if let Some(captures) = regex!("(.+) is at (.+),(.+)").captures(line) {
                    return (
                        captures.get(1).map(|x| x.as_str()).unwrap(),
                        MapInstruction::Coordinate((
                            captures
                                .get(2)
                                .map(|x| x.as_str().parse().unwrap())
                                .unwrap(),
                            captures
                                .get(3)
                                .map(|x| x.as_str().parse().unwrap())
                                .unwrap(),
                        )),
                    );
                }

                if let Some(captures) = regex!("(.+) is (.+),(.+) from (.+)").captures(line) {
                    return (
                        captures.get(1).map(|x| x.as_str()).unwrap(),
                        MapInstruction::Offset(
                            (
                                captures
                                    .get(2)
                                    .map(|x| x.as_str().parse().unwrap())
                                    .unwrap(),
                                captures
                                    .get(3)
                                    .map(|x| x.as_str().parse().unwrap())
                                    .unwrap(),
                            ),
                            captures.get(4).map(|x| x.as_str()).unwrap(),
                        ),
                    );
                }

                if let Some(captures) = regex!("(.+) is between (.+) and (.+)").captures(line) {
                    return (
                        captures.get(1).map(|x| x.as_str()).unwrap(),
                        MapInstruction::Between(
                            captures.get(2).map(|x| x.as_str()).unwrap(),
                            captures.get(3).map(|x| x.as_str()).unwrap(),
                        ),
                    );
                }

                unreachable!()
            })
            .for_each(|(a, b)| {
                coordinates.insert(a, b);
            });

        let mut stack = VecDeque::from(vec!["SHOVEL"]);

        while let Some(location) = stack.pop_front() {
            let b = *coordinates.get(location).unwrap();
            match b {
                MapInstruction::Coordinate(_) => {}
                MapInstruction::Offset(offset, other) => {
                    let other_instruction = *coordinates.get(other).unwrap();

                    if let MapInstruction::Coordinate((x, y)) = other_instruction {
                        coordinates.entry(location).and_modify(|e| {
                            *e = MapInstruction::Coordinate((x + offset.0, y + offset.1))
                        });
                    } else {
                        stack.push_back(other);
                        stack.push_back(location);
                    }
                }
                MapInstruction::Between(lhs, rhs) => {
                    let lhs_instruction = *coordinates.get(lhs).unwrap();
                    let rhs_instruction = *coordinates.get(rhs).unwrap();

                    if let MapInstruction::Coordinate((x, y)) = lhs_instruction
                        && let MapInstruction::Coordinate((x2, y2)) = rhs_instruction
                    {
                        coordinates.entry(location).and_modify(|e| {
                            *e = MapInstruction::Coordinate(((x + x2) / 2, (y + y2) / 2))
                        });
                    } else {
                        stack.push_back(lhs);
                        stack.push_back(rhs);
                        stack.push_back(location);
                    }
                }
            }
        }

        //let a = fun_name(&mut coordinates);

        let MapInstruction::Coordinate(coordinate) = coordinates.get("SHOVEL").unwrap() else {
            unreachable!();
        };

        Ok(*coordinate)
    }

    fn part2() -> Result<(i64, i64), ()> {
        let input = read_to_string_trimmed("inputs/day7.txt");

        let mut coordinates = HashMap::new();

        input
            .split("\n")
            .map(|line| {
                if let Some(captures) = regex!("(.+) is at (.+),(.+)").captures(line) {
                    return (
                        captures.get(1).map(|x| x.as_str()).unwrap(),
                        MapInstruction::Coordinate((
                            captures
                                .get(2)
                                .map(|x| x.as_str().parse().unwrap())
                                .unwrap(),
                            captures
                                .get(3)
                                .map(|x| x.as_str().parse().unwrap())
                                .unwrap(),
                        )),
                    );
                }

                if let Some(captures) = regex!("(.+) is (.+),(.+) from (.+)").captures(line) {
                    return (
                        captures.get(1).map(|x| x.as_str()).unwrap(),
                        MapInstruction::Offset(
                            (
                                captures
                                    .get(2)
                                    .map(|x| x.as_str().parse().unwrap())
                                    .unwrap(),
                                captures
                                    .get(3)
                                    .map(|x| x.as_str().parse().unwrap())
                                    .unwrap(),
                            ),
                            captures.get(4).map(|x| x.as_str()).unwrap(),
                        ),
                    );
                }

                if let Some(captures) = regex!("(.+) is between (.+) and (.+)").captures(line) {
                    return (
                        captures.get(1).map(|x| x.as_str()).unwrap(),
                        MapInstruction::Between(
                            captures.get(2).map(|x| x.as_str()).unwrap(),
                            captures.get(3).map(|x| x.as_str()).unwrap(),
                        ),
                    );
                }

                unreachable!()
            })
            .for_each(|(a, b)| {
                coordinates.insert(a, b);
            });

        let mut variables = HashMap::new();

        let solver = Solver::new();

        for (location, instruction) in &coordinates {
            let locationx = format!("{location}.x");

            variables
                .entry(locationx.clone())
                .or_insert(Real::new_const(locationx.as_str()));

            let locationy = format!("{location}.y");
            variables
                .entry(locationy.clone())
                .or_insert(Real::new_const(locationy.as_str()));

            match instruction {
                Coordinate(_) => {}
                MapInstruction::Offset(_, other) => {
                    let locationx = format!("{other}.x");
                    variables
                        .entry(locationx.clone())
                        .or_insert(Real::new_const(locationx.as_str()));

                    let locationy = format!("{other}.y");
                    variables
                        .entry(locationy.clone())
                        .or_insert(Real::new_const(locationy.as_str()));
                }
                MapInstruction::Between(lhs, rhs) => {
                    let locationx = format!("{lhs}.x");
                    variables
                        .entry(locationx.clone())
                        .or_insert(Real::new_const(locationx.as_str()));

                    let locationy = format!("{lhs}.y");
                    variables
                        .entry(locationy.clone())
                        .or_insert(Real::new_const(locationy.as_str()));

                    let locationx = format!("{rhs}.x");
                    variables
                        .entry(locationx.clone())
                        .or_insert(Real::new_const(locationx.as_str()));

                    let locationy = format!("{rhs}.y");
                    variables
                        .entry(locationy.clone())
                        .or_insert(Real::new_const(locationy.as_str()));
                }
            }
        }

        for (location, instruction) in coordinates {
            let locationx = variables.get(&format!("{location}.x")).unwrap();
            let locationy = variables.get(&format!("{location}.y")).unwrap();

            match instruction {
                Coordinate((x, y)) => {
                    solver.assert(locationx.eq(Real::from_int(&Int::from_i64(x))));
                    solver.assert(locationy.eq(Real::from_int(&Int::from_i64(y))));
                }
                MapInstruction::Offset((x, y), other) => {
                    let otherx = variables.get(&format!("{other}.x")).unwrap();
                    let othery = variables.get(&format!("{other}.y")).unwrap();

                    solver.assert(locationx.eq(otherx + Real::from_int(&Int::from_i64(x))));
                    solver.assert(locationy.eq(othery + Real::from_int(&Int::from_i64(y))));
                }
                MapInstruction::Between(lhs, rhs) => {
                    let lx = variables.get(&format!("{lhs}.x")).unwrap();
                    let ly = variables.get(&format!("{lhs}.y")).unwrap();

                    let rx = variables.get(&format!("{rhs}.x")).unwrap();
                    let ry = variables.get(&format!("{rhs}.y")).unwrap();

                    solver.assert(locationx.eq((lx + rx).div(Real::from_int(&Int::from_i64(2)))));
                    solver.assert(locationy.eq((ly + ry).div(Real::from_int(&Int::from_i64(2)))));
                }
            }
        }

        let xx = variables.get(&format!("X.x")).unwrap();
        let xy = variables.get(&format!("X.y")).unwrap();

        println!("check {:?}", solver.check());

        let model = solver.get_model().unwrap();        
        let a = model.eval(xx, true).unwrap();
        let b = model.eval(xy, true).unwrap();
        println!("a {a:?} {b:?}");

        // for solution in solver.solutions([xx, xy], false).take(1000) {
        //     let solution = solution
        //         .iter()
        //         .println()
        //         .map(Real::as_rational)
        //         .map(Option::unwrap)
        //         .collect_vec();
        //     let (x1, _) = solution[0];
        //     let (x2, _) = solution[1];

        //     println!("x {x1},{x2}");
        // }

        Ok((0, 0))
    }
}
