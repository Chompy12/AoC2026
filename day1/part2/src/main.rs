use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::collections::HashMap;

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();

    let filename = &args[1];
    let file = File::open(filename)?;
    let reader = BufReader::new(file);

    let lines: Vec<String> = reader.lines().filter_map(Result::ok).collect();

    let mut seen_nums: HashMap<String, i32> = HashMap::new();

    for line in lines {
        *seen_nums.entry(line).or_insert(0) += 1;
    }

    let mut min0 = 999999;
    let mut min_value0 = -1;
    let mut min1 = 999999;
    let mut min_value1 = -1;
    let mut min2 = 999999;
    let mut min_value2 = -1;

    for (ID, count) in &seen_nums {
        if *count < min0 {
            min2 = min1;
            min_value2 = min_value1;
            min1 = min0;
            min_value1 = min_value0;
            min0 = *count;
            min_value0 = ID.parse().map_err(|e| {
                io::Error::new(io::ErrorKind::InvalidData, e)
            })?;
        } else if *count < min1 {
            min2 = min1;
            min_value2 = min_value1;
            min1 = *count;
            min_value1 = ID.parse().map_err(|e| {
                io::Error::new(io::ErrorKind::InvalidData, e)
            })?;
        } else if *count < min2 {
            min2 = *count;
            min_value2 = ID.parse().map_err(|e| {
                io::Error::new(io::ErrorKind::InvalidData, e)
            })?;
        }
    }

    let out_num = min_value0 * min_value1 * min_value2;

    println!("{out_num}");

    Ok(())
}
