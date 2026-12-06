use crate::read_input_buffer;
use std::collections::HashMap;
use std::fmt::format;
use std::fs::File;
use std::io::{read_to_string, BufRead, BufReader};
use std::iter::Map;
use std::ops::Deref;

pub fn to_collection(path: &str) -> Vec<(String, i32)> {
    let reader: BufReader<File> = read_input_buffer(path);

    let mut count: HashMap<String, i32> = HashMap::new();
    for line in reader.lines().filter_map(Result::ok) {
        let key: String = line;
        if let Some(value) = count.get_mut(&key) {
            *value += 1;
        } else {
            count.insert(key, 1);
        };
    }

    let mut items: Vec<(String, i32)> = count.into_iter().collect();

    items.sort_by(|a, b| b.1.cmp(&a.1));
    items
}

pub fn part_one(path: &str) -> String {
    let items: Vec<(String, i32)> = to_collection(path);

    items.iter().take(3).map(|x| x.clone().0.parse::<i32>().unwrap()).product::<i32>().to_string()
}


pub fn part_two(path: &str) -> String {
    let items: Vec<(String, i32)> = to_collection(path);

    items.iter().rev().take(3).map(|x| x.clone().0.parse::<i32>().unwrap()).product::<i32>().to_string()
}
