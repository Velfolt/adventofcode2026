use std::{collections::HashSet, fs::read_to_string};

use aoc::{GridPosition, Point, VectorLength};
use itertools::Itertools;

use crate::{
    days::{AocDay, Day3},
};

impl AocDay<usize> for Day3 {
    fn part1() -> Result<usize, ()> {
        let input = read_to_string("inputs/day3.txt").unwrap();
        let input = input.trim();
        let width = input.len().isqrt();
        let points = input
            .chars()
            .filter(|c| *c != '\n')
            .enumerate()
            .filter(|(_, c)| *c == '#')
            .map(|(i, _)| i.to_position(width))
            .collect_vec();

        let mut squares = 0;

        for (x, y) in &points {
            let possible_square_widths = points
                .iter()
                .filter(|(xx, yy)| *yy == *y && *xx > *x)
                .map(|(xx, _)| *xx - x);

            squares += possible_square_widths
                .filter(|&width| {
                    points.contains(&(*x, *y + width)) && points.contains(&(*x + width, *y + width))
                })
                .count();
        }

        Ok(squares)
    }

    fn part2() -> Result<usize, ()> {
        let input = read_to_string("inputs/day3.txt").unwrap();
        let input = input.trim();

        part2(input)
    }
}

fn part2(input: &str) -> Result<usize, ()> {
    let input = input.trim();
    let width = input.len().isqrt();
    let points = input
        .chars()
        .filter(|c| *c != '\n')
        .enumerate()
        .filter(|(_, c)| *c == '#')
        .map(|(i, _)| i.to_position(width))
        .collect_vec();

    let mut squares: HashSet<(
        (usize, usize),
        (usize, usize),
        (usize, usize),
        (usize, usize),
    )> = HashSet::new();

    for (_i, (x, y)) in points.iter().enumerate() {
        let candidates = points
            .iter()
            .filter(|(xx, yy)| (*xx, *yy) != (*x, *y))
            .map(|(xx, yy)| ((Point(*xx, *yy) - Point(*x, *y)).length(), (*xx, *yy)))
            .into_group_map_by(|x| x.0);

        candidates
            .values()
            .filter(|values| values.len() > 1)
            .for_each(|values| {
                for pairs in values.iter().combinations(2) {
                    let (length, (x2, y2)) = &pairs[0];
                    let (_, (x3, y3)) = &pairs[1];

                    let last = points
                        .iter()
                        .filter(|(xx, yy)| (*xx, *yy) != (*x, *y))
                        .filter(|(xx, yy)| {
                            (Point(*xx, *yy) - Point(*x2, *y2)).length() == *length
                                && (Point(*xx, *yy) - Point(*x3, *y3)).length() == *length
                                && (Point(*xx, *yy) - Point(*x, *y)).length() >= *length
                        })
                        .collect_vec();

                    for last in last {
                        let mut square = vec![(*x, *y), (*x2, *y2), (*x3, *y3), *last];
                        square.sort();

                        let is_square = square
                            .iter()
                            .combinations(2)
                            .map(|pair| {
                                (Point(pair[0].0, pair[0].1) - Point(pair[1].0, pair[1].1)).length()
                            })
                            .into_group_map_by(|x| *x);

                        let x = is_square.values().map(|x| x.len()).sorted().collect_vec();
                        if x[0] == 2 && x[1] == 4 {
                            if !squares.contains(&(square[0], square[1], square[2], square[3])) {
                                squares.insert((square[0], square[1], square[2], square[3]));
                            }
                        } else {
                            continue;
                        }
                    }
                }
            });
    }

    Ok(squares.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(
            part2(
                "#...#
.....
.....
.....
#...#"
            )
            .unwrap(),
            1
        );

        assert_eq!(
            part2(
                ".#...
....#
.....
#....
...#.#"
            )
            .unwrap(),
            1
        );

        assert_eq!(
            part2(
                "..#..
.....
#...#
.....
..#.."
            )
            .unwrap(),
            1
        );

        assert_eq!(
            part2(
                "....#..
.......
#......
.......
......#
.......
..#...."
            )
            .unwrap(),
            1
        );

        assert_eq!(
            part2(
                "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"
            )
            .unwrap(),
            6
        );

        assert_eq!(
            part2(
                "..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."
            )
            .unwrap(),
            6
        );

        assert_eq!(
            part2(
                "#.###
.##.#
##.##
.#.#.
.##.#"
            )
            .unwrap(),
            5
        );

        assert_eq!(
            part2(
                "#######
#######
#######
#######
#######
#######
#######"
            )
            .unwrap(),
            196
        );
    }
}
