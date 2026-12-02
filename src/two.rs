#![allow(clippy::missing_docs_in_private_items)]

use std::collections::HashMap;

const FILENAME: &str = "src/two.txt";
const NUM_WAYPOINTS: usize = 6;
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Waypoint {
    pub fn new(byte: u8) -> Result<Self, String> {
        match byte {
            b'r' => Ok(Self::Red),
            b'o' => Ok(Self::Orange),
            b'y' => Ok(Self::Yellow),
            b'g' => Ok(Self::Green),
            b'b' => Ok(Self::Blue),
            b'v' => Ok(Self::Violet),
            _ => Err(String::from("Invalid waypoint!")),
        }
    }

    pub const fn next(self) -> Self {
        match self {
            Self::Red => Self::Orange,
            Self::Orange => Self::Yellow,
            Self::Yellow => Self::Green,
            Self::Green => Self::Blue,
            Self::Blue => Self::Violet,
            Self::Violet => Self::Red,
        }
    }

    pub const fn prev(self) -> Self {
        match self {
            Self::Red => Self::Violet,
            Self::Orange => Self::Red,
            Self::Yellow => Self::Orange,
            Self::Green => Self::Yellow,
            Self::Blue => Self::Green,
            Self::Violet => Self::Blue,
        }
    }

    pub fn distance(self, other: Self) -> i32 {
        if self == other {
            // we must move forward to the next one, even if we are on the waypoint
            #[allow(clippy::cast_possible_wrap, clippy::cast_possible_truncation)]
            return NUM_WAYPOINTS as i32;
        }

        // taking abs instead of mod results in bidirectional travel; not what we want
        #[allow(clippy::cast_possible_wrap, clippy::cast_possible_truncation)]
        (other as i32 - self as i32).rem_euclid(NUM_WAYPOINTS as i32)
    }
}

pub fn run1() -> Result<i32, Box<dyn std::error::Error>> {
    let input = std::fs::read_to_string(FILENAME)?;
    let mut cur = Waypoint::Red;
    let mut distance: i32 = 0;
    for instruction in input.trim().bytes() {
        let new = Waypoint::new(instruction)?;
        distance += cur.distance(new);
        cur = new;
    }
    Ok(distance)
}

pub fn run2() -> Result<i32, Box<dyn std::error::Error>> {
    let input = std::fs::read_to_string(FILENAME)?;

    // Create mapping of how many of each waypoint we have
    let mut instruction_to_count = HashMap::<Waypoint, u64>::new();
    for instruction in input.trim().bytes() {
        *instruction_to_count
            .entry(Waypoint::new(instruction)?)
            .or_insert(0) += 1;
    }

    // Loop through remaining instructions until we are out
    let mut cur = Waypoint::Red;
    let mut distance: i32 = 0;
    while !instruction_to_count.is_empty() {
        // Best we can do is go to the same waypoint, max distance
        let mut new = cur;
        loop {
            if let Some(num) = instruction_to_count.get_mut(&new) {
                // Found one!
                *num -= 1;
                if *num == 0 {
                    // No more instructions remaining
                    instruction_to_count.remove(&new);
                }
                break;
            }
            // If we've reached the next waypoint and we don't have an instruction left, we're out of instructions
            if new == cur.next() {
                return Ok(distance);
            }
            // Next best we can do is go backwards to maximize distance
            new = new.prev();
        }

        distance += cur.distance(new);
        cur = new;
    }

    // On the off chance we happen to end perfectly-on-time
    Ok(distance)
}
