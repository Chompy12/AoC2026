use std::{env, fs, io};

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();

    let filename = &args[1];
    let file = fs::read_to_string(filename)?;

    let mut current_waypoint: i32 = 0;
    let mut total_traveled_distance = 0;
    let mut instructions: Vec<i32> =  Vec::new();

    for character in file.chars() {
        let waypoint_num: i32 = match character {
            'r' => 6,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => 0,
        };
        instructions.push(waypoint_num);
    }
    instructions.sort(); instructions.reverse();

    for instruction in instructions {
        let waypoint_num: i32 = instruction;
        // dbg!(waypoint_num);
        let mut traveled_distance = (waypoint_num - current_waypoint).rem_euclid(6);
        // dbg!(traveled_distance);
        if traveled_distance == 0 {
            traveled_distance = 6;
        }
        total_traveled_distance += traveled_distance;
        // dbg!(total_traveled_distance);
        current_waypoint = waypoint_num;
        // dbg!(current_waypoint);
    }

    println!("{total_traveled_distance}");

    Ok(())
}
