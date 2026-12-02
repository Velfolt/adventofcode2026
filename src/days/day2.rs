use std::{collections::VecDeque, fs::read_to_string};

use crate::days::{AocDay, Day2};

const S: &str = "roygbv";
const LEN: usize = S.len();

impl AocDay<usize> for Day2 {
    fn part1() -> Result<usize, ()> {
        let input = read_to_string("inputs/day2.txt").unwrap();
        let input = input.trim();

        let (_, pos) = input.chars().fold((0, 0), |(offset, pos), c| {
            let (increase, p) = find_increase(c, offset);

            (p, pos + increase)
        });

        Ok(pos)
    }

    fn part2() -> Result<usize, ()> {
        let input = read_to_string("inputs/day2.txt").unwrap();
        let input = input.trim();

        let (_, pos, _) = input.chars().fold(
            (0, 0, VecDeque::from_iter(input.chars())),
            |(offset, pos, mut choices), _| {
                let ((increase, choice_index), index) = choices
                    .iter()
                    .enumerate()
                    .map(|(i, x)| (find_increase(*x, offset), i))
                    .max()
                    .unwrap();

                choices.remove(index);

                (choice_index, pos + increase, choices)
            },
        );

        Ok(pos)
    }
}

fn find_increase(c: char, offset: usize) -> (usize, usize) {
    let p = match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!(),
    };

    (
        if offset > p {
            (LEN - offset) + p
        } else if p - offset == 0 {
            LEN
        } else {
            p - offset
        },
        p,
    )
}
