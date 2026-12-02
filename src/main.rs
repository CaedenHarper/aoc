mod days;
use days::{one, two};

fn one() {
    let res = one::run1();
    match res {
        Ok(ans) => println!("{ans}"),
        Err(e) => println!("{e}"),
    }

    let res = one::run2();
    match res {
        Ok(ans) => println!("{ans}"),
        Err(e) => println!("{e}"),
    }
}

fn two() {
    let res = two::run1();
    match res {
        Ok(ans) => println!("{ans}"),
        Err(e) => println!("{e}"),
    }

    let res = two::run2();
    match res {
        Ok(ans) => println!("{ans}"),
        Err(e) => println!("{e}"),
    }
}

fn main() {
    one();
    two();
}
