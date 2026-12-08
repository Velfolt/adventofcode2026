use std::collections::{HashMap, VecDeque};

use aoc::{AdventOfCodeIteratorUtils, read_to_string_trimmed};
use regex::regex;

use crate::days::{AocDay, Day7};

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
enum MapInstruction<'a> {
    Coordinate((isize, isize)),
    Offset((isize, isize), &'a str),
    Between(&'a str, &'a str),
}

impl AocDay<(isize, isize)> for Day7 {
    fn part1() -> Result<(isize, isize), ()> {
        let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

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
            .println()
            .for_each(|(a, b)| {
                coordinates.insert(a, b);
            });

        let mut stack = VecDeque::from(vec!["SHOVEL"]);

        while let Some(location) = stack.pop_front() {
	    println!("{location}");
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

		    if let MapInstruction::Coordinate((x, y)) = lhs_instruction && let MapInstruction::Coordinate((x2, y2)) = rhs_instruction {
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
            //println!("{a} {b:?}");
        }

        //let a = fun_name(&mut coordinates);

	let MapInstruction::Coordinate(coordinate) = coordinates.get("SHOVEL").unwrap() else {
	    unreachable!();
	};

        Ok(*coordinate)
    }

    fn part2() -> Result<(isize, isize), ()> {
        let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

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
            .println()
            .for_each(|(a, b)| {
                coordinates.insert(a, b);
            });

	let start = "S";

        let mut stack = VecDeque::from(vec![start]);

        while let Some(location) = stack.pop_front() {
	    println!("{location}");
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

		    if let MapInstruction::Coordinate((x, y)) = lhs_instruction && let MapInstruction::Coordinate((x2, y2)) = rhs_instruction {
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
            //println!("{a} {b:?}");
        }

        //let a = fun_name(&mut coordinates);

	let MapInstruction::Coordinate(coordinate) = coordinates.get(start).unwrap() else {
	    unreachable!();
	};

        Ok(*coordinate)
    }
}
