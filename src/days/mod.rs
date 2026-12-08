use std::fmt::Debug;
use std::time::Instant;

mod day1;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;
mod day7;

#[derive(Debug, Default)]
pub struct Day1;

#[derive(Debug, Default)]
pub struct Day2;

#[derive(Debug, Default)]
pub struct Day3;

#[derive(Debug, Default)]
pub struct Day4;

#[derive(Debug, Default)]
pub struct Day5;

#[derive(Debug, Default)]
pub struct Day6;

#[derive(Debug, Default)]
pub struct Day7;

pub trait AocDay<T: Debug> {
    fn part1() -> Result<T, ()>;
    fn part2() -> Result<T, ()>;

    fn execute(&self)
    where
        Self: Debug,
    {
        self.measure(1, || Self::part1());
        self.measure(2, || Self::part2());
    }

    fn measure<F: Fn() -> Result<T, ()>>(&self, part: u8, f: F)
    where
        T: Debug,
        Self: Debug,
    {
        let instant = Instant::now();

        f().map_or_default(|f| {
            println!(
                "{self:#?} part{part} Result: {f:?} Duration: {:?}",
                instant.elapsed()
            )
        });
    }
}
