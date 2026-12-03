#![allow(
    clippy::cast_sign_loss,
    reason = "We are sure all casts from i32 to usize will not wrap as all i32 components are guaranteed to be non-negative."
)]
const FILENAME: &str = "inputs/three.txt";

// TODO: refactor
pub fn run1() -> Result<u64, Box<dyn std::error::Error>> {
    let raw_input = std::fs::read_to_string(FILENAME)?;
    let input = raw_input.trim();
    let temp_lines: Vec<_> = input.lines().collect();

    let num_rows = temp_lines.len();
    let num_cols = temp_lines[0].len();

    let mut bytes: Vec<_> = input.bytes().collect();
    // Remove newlines
    bytes.retain(|&b| b != b'\n');
    let bytes = bytes;

    let mut num_squares = 0;
    // we may omit the final row and column, as no squares can come from them
    for top_row in 0..(num_rows - 1) {
        for left_col in 0..(num_cols - 1) {
            let top_left_byte = bytes[top_row * num_cols + left_col];
            if top_left_byte != b'#' {
                // No top left of square here
                continue;
            }
            // Top left of square; find top right
            for right_col in (left_col + 1)..num_cols {
                let top_right_byte = bytes[top_row * num_cols + right_col];
                if top_right_byte != b'#' {
                    // No top right of square here!
                    continue;
                }
                // Possible top right of square; ensure bottom left and right are both square
                let distance = right_col - left_col;
                let bottom_row = top_row + distance;
                if bottom_row < num_rows
                    && bytes[bottom_row * num_cols + left_col] == b'#'
                    && bytes[bottom_row * num_cols + right_col] == b'#'
                {
                    // Found a square!
                    num_squares += 1;
                }
            }
        }
    }

    Ok(num_squares)
}

pub fn run2() -> Result<u64, Box<dyn std::error::Error>> {
    let raw_input = std::fs::read_to_string(FILENAME)?;
    let input = raw_input.trim();
    let temp_lines: Vec<_> = input.lines().collect();

    let num_rows = i32::try_from(temp_lines.len())?;
    let num_cols = i32::try_from(temp_lines[0].len())?;

    let mut bytes: Vec<_> = input.bytes().collect();
    // Remove newlines
    bytes.retain(|&b| b != b'\n');
    let bytes = bytes;

    let mut num_squares = 0;
    // we may omit the final row and column, as no squares can come from them
    for top_left_row in 0..(num_rows - 1) {
        for top_left_col in 0..(num_cols - 1) {
            let top_left_byte = bytes[(top_left_row * num_cols + top_left_col) as usize];
            if top_left_byte != b'#' {
                // No top left of square here
                continue;
            }

            // Top left of square; find top right, which may be below top left
            for top_right_row in top_left_row..num_rows {
                for top_right_col in (top_left_col + 1)..num_cols {
                    let top_right_byte = bytes[(top_right_row * num_cols + top_right_col) as usize];
                    if top_right_byte != b'#' {
                        // No top right of square here!
                        continue;
                    }
                    // Possible top right of square; ensure bottom left and right are both square
                    let x_distance = top_right_col - top_left_col;
                    let y_distance = top_right_row - top_left_row;

                    let bottom_left_row = top_left_row + x_distance;
                    let bottom_left_col = top_left_col - y_distance;
                    // bottom left out of bounds
                    if !(bottom_left_row >= 0
                        && bottom_left_row < num_rows
                        && bottom_left_col >= 0
                        && bottom_left_col < num_cols)
                    {
                        continue;
                    }

                    let bottom_right_row = bottom_left_row + y_distance;
                    let bottom_right_col = bottom_left_col + x_distance;
                    // bottom right out of bounds
                    if !(bottom_right_row >= 0
                        && bottom_right_row < num_rows
                        && bottom_left_col >= 0
                        && bottom_left_col < num_cols)
                    {
                        continue;
                    }

                    if bytes[(bottom_left_row * num_cols + bottom_left_col) as usize] == b'#'
                        && bytes[(bottom_right_row * num_cols + bottom_right_col) as usize] == b'#'
                    {
                        // Found a square!
                        num_squares += 1;
                    }
                }
            }
        }
    }

    Ok(num_squares)
}
