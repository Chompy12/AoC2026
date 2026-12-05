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
            for y2 in y1..map.len() {
                let dy = y2 - y1;
                for x2 in x1+1..map[y2].len() {
                    if !map[y2][x2] {continue}
                    let dx = x2 - x1;

                    let y3 = y1 + dx;
                    let y4 = y2 + dx;

                    if y4 >= map.len() || dy > x1 {
                        continue;
                    }

                    let x3 = x1 - dy;
                    let x4 = x2 - dy;
                    
                    if map[y3][x3] && map[y4][x4] {
                        num_squares += 1;
                    }
                }
            }
        }
    }

    println!("{num_squares}");

    Ok(())
}