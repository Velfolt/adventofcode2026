use std::{fmt::Debug, fs::read_to_string, ops::Sub};

pub fn read_to_string_trimmed(path: &str) -> String {
    let contents = read_to_string(path).unwrap();

    contents.trim().to_owned()
}

pub struct InspectPrint<I: Iterator> {
    iter: I,
}

impl<I: Iterator> Iterator for InspectPrint<I>
where
    I::Item: Debug,
{
    type Item = I::Item;

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(item) = self.iter.next() {
            println!("{:?}", item);

            return Some(item);
        }

        None
    }
}

pub trait AdventOfCodeIteratorUtils: Iterator {
    fn println(self) -> InspectPrint<Self>
    where
        Self: Sized,
        Self::Item: Debug,
    {
        InspectPrint { iter: self }
    }
}

impl<I: Iterator> AdventOfCodeIteratorUtils for I {}

pub trait GridPosition {
    fn to_position(&self, width: Self) -> (Self, Self)
    where
        Self: Sized;
}

impl GridPosition for usize {
    fn to_position(&self, width: usize) -> (usize, usize) {
        (*self % width, *self / width)
    }
}

pub trait GridIndex {
    fn to_index(&self, width: usize) -> usize;
}

impl GridIndex for (usize, usize) {
    fn to_index(&self, width: usize) -> usize {
        self.1 * width + self.0
    }
}

pub struct Point(pub usize, pub usize);

impl Sub for Point {
    type Output = (i64, i64);

    fn sub(self, rhs: Self) -> Self::Output {
        (self.0 as i64 - rhs.0 as i64, self.1 as i64 - rhs.1 as i64)
    }
}

pub trait VectorLength {
    fn length(&self) -> isize;
}

impl VectorLength for (i64, i64) {
    fn length(&self) -> isize {
        (self.0 * self.0 + self.1 * self.1) as isize
    }
}
