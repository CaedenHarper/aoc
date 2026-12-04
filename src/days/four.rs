const FILENAME: &str = "inputs/four.txt";
const WILDCARD: char = '?';

// For a string of length n, each character at index i must match every character in the barcode at indices congruent to 0 mod i
// In other words, the ith character must match every character which is a multiple of i in the barcode
// This allows us to reject bad chars quickly by only checking barcode_length / n chars.
fn find_next_char(barcode: &[char], charset: &[char], offset: usize, len: usize) -> Option<char> {
    'try_next_char: for char in charset {
        let mut i = offset;
        while i < barcode.len() {
            // doesn't work
            if !(barcode[i] == WILDCARD || barcode[i] == *char) {
                continue 'try_next_char;
            }
            i += len;
        }
        // This char works!
        return Some(*char);
    }
    None
}

fn try_length(barcode: &[char], charset: &[char], len: usize) -> bool {
    for offset in 0..len {
        if find_next_char(barcode, charset, offset, len).is_none() {
            // No possible next char. We are done.
            return false;
        }
    }
    // All chars succeeded!
    true
}

pub fn run1() -> Result<u64, Box<dyn std::error::Error>> {
    let input = std::fs::read_to_string(FILENAME)?;
    let mut sum = 0;
    for barcode in input.trim().lines() {
        let barcode: Vec<_> = barcode.chars().collect();
        let charset = ['r', 'o', 'y', 'g', 'b', 'v'];

        for len in 1..=barcode.len() {
            if try_length(&barcode, &charset, len) {
                sum += len as u64;
                break;
            }
        }
    }

    Ok(sum)
}

pub fn run2() -> Result<u64, Box<dyn std::error::Error>> {
    let mut barcode = std::fs::read_to_string(FILENAME)?;
    barcode.retain(|c| c != '\n');
    let barcode: Vec<_> = barcode.chars().collect();

    let charset = ['r', 'o', 'y', 'g', 'b', 'v'];
    for len in 1..barcode.len() {
        if try_length(&barcode, &charset, len) {
            return Ok(len as u64);
        }
    }

    // The best we can do is the entire barcode verbatim
    Ok(barcode.len() as u64)
}
