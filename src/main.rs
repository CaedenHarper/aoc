/// first day
mod one;

fn main() {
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
