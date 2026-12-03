pub mod days;
mod lib;

use crate::days::*;

fn main() {
    Day1::default().execute();
    Day2::default().execute();
    Day3::default().execute();
}
