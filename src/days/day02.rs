use std::collections::HashMap;
use std::fmt::format;
use crate::read_input;


// a modular can be just caludlate this, overwrite this for part 2 but wahgtever
fn distance_mapping(waypoint: Box<[&str]>) -> HashMap<&str, HashMap<&str, i32>> {
    let mut waypoint_distance: HashMap<&str, HashMap<&str, i32>> = HashMap::new();

    for (i, value) in waypoint.iter().enumerate() {
        let mut j: usize = (i + 1) % waypoint.len();
        let mut distance_map = HashMap::new();
        distance_map.insert(*value, waypoint.len() as i32);
        let mut index = 1;

        while j != i {
            distance_map.insert(*waypoint.get(j).unwrap(), index);
            j = (j + 1) % waypoint.len();
            index += 1;
        }

        waypoint_distance.insert(value, distance_map);
    }

    waypoint_distance
}

fn calculate_distance(instruction: String, waypoint_distance: HashMap<&str, HashMap<&str, i32>>) -> i32 {

    let mut letter= String::from("r");
    let mut distance = 0;

    for c in instruction.chars() {
        let v = waypoint_distance.get(letter.as_str()).unwrap().get(c.to_string().as_str()).unwrap();
        distance += v;
        letter = c.to_string();
    }
    distance
}

pub fn part_one(path: &str) -> String {
    // roygbv
    let waypoint: [&str; 6] = ["r", "o", "y", "g", "b", "v"];

    let waypoint_distance = distance_mapping(Box::from(waypoint));

    let instruction: String = read_input(path).concat();
    let distance = calculate_distance(instruction, waypoint_distance);

    distance.to_string()
}


pub fn part_two(path: &str) -> String {
    let instructions: String = read_input(path).concat();



    let waypoint: [&str; 6] = ["r", "o", "y", "g", "b", "v"];

    let waypoint_distance: HashMap<&str, HashMap<&str, i32>> = distance_mapping(Box::from(waypoint));

    let mut parts: Vec<String> = instructions.split("").filter(|s| !s.is_empty()).map(|s| s.to_string()).collect();
    parts.sort_by(|a, b| (-1 * waypoint_distance.get("r").unwrap().get(a.as_str()).unwrap()).cmp( &(-1 * waypoint_distance.get("r").unwrap().get(b.as_str()).unwrap())));




    let distance: i32 = calculate_distance(parts.concat(), waypoint_distance);
    distance.to_string()
}