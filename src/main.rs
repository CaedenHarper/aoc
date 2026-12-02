/// first day
mod one;

/// answer for part 1
const PART1ANSWER: u64 = 114_404_778;
/// answer for part 2
const PART2ANSWER: u64 = 301_848_182;

fn main() {
    let res = one::run1();
    match res {
        Ok(ans) => {
            assert_eq!(ans, PART1ANSWER);
            println!("{ans}");
        }
        Err(e) => println!("{e}"),
    }

    let res = one::run2();
    match res {
        Ok(ans) => {
            assert_eq!(ans, PART2ANSWER);
            println!("{ans}");
        }
        Err(e) => println!("{e}"),
    }
}
