#![allow(clippy::missing_docs_in_private_items)]
mod one;
mod two;

fn one() {
    let res = one::run1();
    match res {
        Ok(ans) => {
            assert_eq!(ans, one::PART1ANSWER);
            println!("{ans}");
        }
        Err(e) => println!("{e}"),
    }

    let res = one::run2();
    match res {
        Ok(ans) => {
            assert_eq!(ans, one::PART2ANSWER);
            println!("{ans}");
        }
        Err(e) => println!("{e}"),
    }
}

fn two() {
    let res = two::run1();
    match res {
        Ok(ans) => {
            // assert_eq!(ans, two::PART1ANSWER);
            println!("{ans}");
        }
        Err(e) => println!("{e}"),
    }

    let res = two::run2();
    match res {
        Ok(ans) => {
            // assert_eq!(ans, two::PART2ANSWER);
            println!("{ans}");
        }
        Err(e) => println!("{e}"),
    }
}

fn main() {
    one();
}
