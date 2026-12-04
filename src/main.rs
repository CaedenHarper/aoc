mod days;
use days::{four, one, three, two};

use std::fmt::Display;

fn run<T: Display, E: Display>(f: impl FnOnce() -> Result<T, E>) {
    match f() {
        Ok(ans) => println!("{ans}"),
        Err(e) => println!("{e}"),
    }
}

// Macro which automatically runs each part of a day.
macro_rules! run_day {
    ($day:ident) => {{
        run($day::run1);
        run($day::run2);
    }};
}

fn main() {
    run_day!(one);
    run_day!(two);
    run_day!(three);
    run_day!(four);
}
