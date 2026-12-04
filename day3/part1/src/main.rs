use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();

    let filename = &args[1];
    let file = File::open(filename)?;
    let reader = BufReader::new(file);

    let lines: Vec<String> = reader.lines().filter_map(Result::ok).collect();

    let mut map: Vec<Vec<bool>> = Vec::new();

    for line in lines {
        let mut map_line: Vec<bool> = Vec::new();
        
        for character in line.chars() {
            map_line.push(match character {
                '#' => true,
                _ => false
            })
        }

        map.push(map_line);
    }

    let mut num_squares = 0;

    for y1 in 0..map.len() {
        for x1 in 0..map[y1].len() {
            if !map[y1][x1] {continue;}
            for x2 in x1+1..map[y1].len() {
                if !map[y1][x2] {continue;}
                let d = x2 - x1;
                let y2 = y1 + d;
                if y2 < map.len() && map[y2][x1] && map[y2][x2] {
                    num_squares += 1;
                }
            }
        }
    }

    println!("{num_squares}");

    Ok(())
}
