mod days;
use days::{five, four, one, six, three, two};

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
        print!("Running day {}:\n1) ", stringify!($day));
        run($day::run1);
        print!("2) ");
        run($day::run2);
        println!();
    }};
}

fn main() {
    run_day!(one);
    run_day!(two);
    run_day!(three);
    run_day!(four);
    run_day!(five);
    run_day!(six);
}
