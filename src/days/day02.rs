use std::collections::HashMap;
use std::fmt::format;
use std::hash::Hash;
use crate::read_input;


const WAYPOINT_ORDER: [&str; 6] = ["r", "o", "y", "g", "b", "v"];


// a modular can be just caludlate this, overwrite this for part 2 but wahgtever
fn distance_mapping(waypoint: [&str;6]) -> HashMap<&str,  i32> {
    let mut waypoint_distance = HashMap::new();

    for (i, value) in waypoint.iter().enumerate() {
        waypoint_distance.insert(*value, i as i32);
    }
    waypoint_distance
}

fn get_total_distance(instruction: String) -> i32 {

    let mut letter= String::from("r");
    let mut distance = 0;

    let distance_mapping = distance_mapping(WAYPOINT_ORDER);
    for c in instruction.chars() {
        distance += calculate_distance(letter, c.to_string(), &distance_mapping) as i32;
        letter = c.to_string();
    }
    distance
}

fn calculate_distance(start: String, end: String, mapping: &HashMap<&str, i32>) -> i32 {
    let distance = ( mapping[end.as_str()] - mapping[start. as_str()] + mapping.len() as i32)  % mapping.len() as i32;
    if (distance == 0 ){
        mapping.len() as i32
    } else {
        distance
    }
}


pub fn part_one(path: &str) -> String {
    // roygbv

    let instruction: String = read_input(path).concat();
    let distance = get_total_distance(instruction);

    distance.to_string()
}

fn base_distance(to: &str) -> i32 {
    calculate_distance(String::from("r"), to.to_string(), &distance_mapping(WAYPOINT_ORDER))
}


pub fn part_two(path: &str) -> String {
    let instructions: String = read_input(path).concat();

    let mut parts: Vec<String> = instructions.split("").filter(|s| !s.is_empty()).map(|s| s.to_string()).collect();
    parts.sort_by(|a, b| (-1 * base_distance(a)).cmp( &(-1 * base_distance(b) )));



    let distance: i32 = get_total_distance(parts.concat());
    distance.to_string()
}