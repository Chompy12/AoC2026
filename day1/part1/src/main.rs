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

    let mut max0 = 0;
    let mut max_value0 = -1;
    let mut max1 = 0;
    let mut max_value1 = -1;
    let mut max2 = 0;
    let mut max_value2 = -1;

    for (ID, count) in &seen_nums {
        if *count > max0 {
            max2 = max1;
            max_value2 = max_value1;
            max1 = max0;
            max_value1 = max_value0;
            max0 = *count;
            max_value0 = ID.parse().map_err(|e| {
                io::Error::new(io::ErrorKind::InvalidData, e)
            })?;
        } else if *count > max1 {
            max2 = max1;
            max_value2 = max_value1;
            max1 = *count;
            max_value1 = ID.parse().map_err(|e| {
                io::Error::new(io::ErrorKind::InvalidData, e)
            })?;
        } else if *count > max2 {
            max2 = *count;
            max_value2 = ID.parse().map_err(|e| {
                io::Error::new(io::ErrorKind::InvalidData, e)
            })?;
        }
    }

    let out_num = max_value0 * max_value1 * max_value2;

    println!("{out_num}");

    Ok(())
}
