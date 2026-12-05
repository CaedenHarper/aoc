use std::collections::HashSet;
use std::collections::VecDeque;

const FILENAME: &str = "inputs/five.txt";

#[derive(Debug, Copy, Clone)]
enum Command {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace { main_val: u64, secondary_val: u64 },
    Octal,
    Backspace,
}

#[allow(clippy::unwrap_used, clippy::panic)]
fn parse_token(token: &str) -> Command {
    let mut chars: VecDeque<_> = token.chars().collect();
    // Consume [
    assert_eq!(chars.pop_front().unwrap(), '[');
    match chars.front().unwrap() {
        '0'..='9' => {
            // Could be Append or Replace
            let mut main_val: String = String::new();
            while chars.front().unwrap().is_ascii_digit() {
                main_val.push(chars.pop_front().unwrap());
            }

            if *chars.front().unwrap() == ']' {
                // Append path
                assert_eq!(chars.pop_front().unwrap(), ']');
                return Command::Append(main_val.parse::<u64>().unwrap());
            }
            // Replace path
            assert_eq!(chars.pop_front().unwrap(), '-');
            assert_eq!(chars.pop_front().unwrap(), '>');
            let mut secondary_val: String = String::new();
            while chars.front().unwrap().is_ascii_digit() {
                secondary_val.push(chars.pop_front().unwrap());
            }
            assert_eq!(chars.pop_front().unwrap(), ']');
            Command::Replace {
                main_val: main_val.parse::<u64>().unwrap(),
                secondary_val: secondary_val.parse::<u64>().unwrap(),
            }
        }
        '*' => {
            // Multiply
            assert_eq!(chars.pop_front().unwrap(), '*');
            let mut val: String = String::new();
            while chars.front().unwrap().is_ascii_digit() {
                val.push(chars.pop_front().unwrap());
            }
            assert_eq!(chars.pop_front().unwrap(), ']');
            Command::Multiply(val.parse::<u64>().unwrap())
        }
        '/' => {
            // Divide
            assert_eq!(chars.pop_front().unwrap(), '/');
            let mut val: String = String::new();
            while chars.front().unwrap().is_ascii_digit() {
                val.push(chars.pop_front().unwrap());
            }
            assert_eq!(chars.pop_front().unwrap(), ']');
            Command::Divide(val.parse::<u64>().unwrap())
        }
        'o' => {
            // Octal
            assert_eq!(chars.pop_front().unwrap(), 'o');
            assert_eq!(chars.pop_front().unwrap(), 'c');
            assert_eq!(chars.pop_front().unwrap(), 't');
            assert_eq!(chars.pop_front().unwrap(), ']');
            Command::Octal
        }
        'b' => {
            // bksp
            assert_eq!(chars.pop_front().unwrap(), 'b');
            assert_eq!(chars.pop_front().unwrap(), 'k');
            assert_eq!(chars.pop_front().unwrap(), 's');
            assert_eq!(chars.pop_front().unwrap(), 'p');
            assert_eq!(chars.pop_front().unwrap(), ']');
            Command::Backspace
        }
        _ => panic!("unsupported command!"),
    }
}

fn parse_input(input: &str) -> Vec<Command> {
    let mut out = Vec::new();
    for token in input.split(' ') {
        out.push(parse_token(token));
    }
    out
}

fn apply_command(mut state: u64, command: Command) -> u64 {
    match command {
        Command::Append(val) => 10 * state + val,
        Command::Multiply(val) => state * val,
        Command::Divide(val) => state / val,
        Command::Replace {
            main_val,
            secondary_val,
        } => {
            // This is probably pretty slow
            let str = state.to_string();
            let new = str.replace(&main_val.to_string(), &secondary_val.to_string());
            #[allow(clippy::unwrap_used)]
            new.parse::<u64>().unwrap()
        }
        Command::Backspace => state / 10, // removes last digit
        Command::Octal => {
            let mut octal = 0;
            let mut place = 1;

            while state > 0 {
                octal += (state % 8) * place;
                state /= 8;
                place *= 10;
            }

            octal
        }
    }
}

// New value, did_overflow
fn apply_command_safe(state: u64, command: Command) -> (u64, bool) {
    let new = apply_command(state, command);
    if new >= 10_000 {
        // Too big
        return (state, true);
    }
    (new, false)
}

fn product(possible_commands: &[Command], len: usize) -> Vec<Vec<Command>> {
    if len == 0 {
        return vec![vec![]];
    }

    let mut out = Vec::new();
    for command in possible_commands {
        for mut perm in product(possible_commands, len - 1) {
            perm.insert(0, *command);
            out.push(perm);
        }
    }
    out
}

fn can_make_val(val: u64, possible_commands: &[Command]) -> bool {
    const MAX_BUTTONS: usize = 3;
    for perm in product(possible_commands, MAX_BUTTONS) {
        let mut state: u64 = 0;
        for command in perm {
            state = apply_command(state, command);
            // If we get the right value right away with < MAX_BUTTONS we still win
            if state == val {
                return true;
            }
        }
    }
    // Couldn't find one
    false
}

fn can_make_val_unlimited(
    val: u64,
    possible_commands: &[Command],
    memo: &mut HashSet<u64>,
) -> bool {
    if memo.contains(&val) {
        return true;
    }

    for max_buttons in 1..=6 {
        for perm in product(possible_commands, max_buttons) {
            let mut state = 0;
            for command in perm {
                let (new, overflow) = apply_command_safe(state, command);
                memo.insert(new);
                if new == val {
                    return true;
                }

                if overflow {
                    break;
                }

                state = new;
            }
        }
    }
    // Couldn't find one
    false
}

pub fn run1() -> Result<u64, Box<dyn std::error::Error>> {
    /// Assuming 1-digit A and B, largest we can make is 999 with [9][9][9]
    const MAX: u64 = 1000;

    let input = std::fs::read_to_string(FILENAME)?;
    let input = input.trim();

    let possible_commands = parse_input(input);
    let mut sum: u64 = 0;
    for val in 1..=MAX {
        if can_make_val(val, &possible_commands) {
            sum += val;
        }
    }

    Ok(sum)
}

pub fn run2() -> Result<u64, Box<dyn std::error::Error>> {
    /// Can not display 10,000 or more
    const MAX: u64 = 9999;

    let input = std::fs::read_to_string(FILENAME)?;
    let input = input.trim();

    let possible_commands = parse_input(input);
    let mut sum: u64 = 0;
    let mut memo = HashSet::new();
    memo.insert(0);
    for val in 1..=MAX {
        if can_make_val_unlimited(val, &possible_commands, &mut memo) {
            sum += val;
        }
    }

    Ok(sum)
}
