use std::env;
use std::fs;
use std::io;

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();

    let filename = &args[1];
    let mut file = fs::read_to_string(filename)?;

    file.retain(|ch| !ch.is_whitespace()); // Remove all whitespace

    let mut required_instructions_total = 0;

    let mut mod_positions: Vec<char> = Vec::new();
    for possible_len in 1..=file.len() {
        mod_positions.push('.');
        for i in 0..mod_positions.len() {
            mod_positions[i] = '.';
        }

        let mut length_is_min = true;

        for (index, character) in file.chars().enumerate() {
            let mod_idx = index % possible_len;
            if !check_valid_char(character, &mod_positions, mod_idx) {
                length_is_min = false;
                break;
            }
            if mod_positions[mod_idx] == '.' && character != '?' {
                mod_positions[mod_idx] = character;
            }
        }

        if length_is_min {
            // dbg!(possible_len);
            required_instructions_total += possible_len;
            // dbg!(idx);
            // dbg!(required_instructions_total);
            break;
        }
    }


    println!("{required_instructions_total}");

    Ok(())
}

fn check_valid_char(character: char, mod_positions: &Vec<char>, mod_idx: usize) -> bool {
    match character {
        '?' => true,
        _ => mod_positions[mod_idx] == '.' || character == mod_positions[mod_idx]
    }
}