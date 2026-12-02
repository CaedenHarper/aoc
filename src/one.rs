use std::collections::HashMap;

/// Input to part 1 and 2
const FILENAME: &str = "src/one.txt";
/// answer for part 1
pub const PART1ANSWER: u64 = 114_404_778;
/// answer for part 2
pub const PART2ANSWER: u64 = 301_848_182;

/// Solve day one/1
pub fn run1() -> Result<u64, Box<dyn std::error::Error>> {
    let mut id_to_count = HashMap::<u64, u64>::new();

    let in1 = std::fs::read_to_string(FILENAME)?;
    for line in in1.lines() {
        let id: u64 = line.parse()?;
        *id_to_count.entry(id).or_insert(0) += 1;
    }

    let mut counts: Vec<_> = id_to_count.iter().collect();
    counts.sort_by(|a, b| b.1.cmp(a.1));

    Ok(counts[0].0 * counts[1].0 * counts[2].0)
}

/// Solve day one/2
pub fn run2() -> Result<u64, Box<dyn std::error::Error>> {
    let mut id_to_count = HashMap::<u64, u64>::new();

    let in1 = std::fs::read_to_string(FILENAME)?;
    for line in in1.lines() {
        let id: u64 = line.parse()?;
        *id_to_count.entry(id).or_insert(0) += 1;
    }

    let mut counts: Vec<_> = id_to_count.iter().collect();
    counts.sort_by(|a, b| a.1.cmp(b.1));

    Ok(counts[0].0 * counts[1].0 * counts[2].0)
}
