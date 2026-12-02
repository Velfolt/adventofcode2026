use std::time::Instant;

mod day1;
mod day2;

pub struct Day1;
pub struct Day2;

pub trait AocDay {
    fn part1();
    fn part2();

    fn execute() {
        measure(|| Self::part1());
        measure(|| Self::part2());
    }
}

fn measure<T: Fn()>(f: T) {
    let instant = Instant::now();

    f();

    println!("Duration: {:?}\n", instant.elapsed())
}