use std::collections::{HashMap, HashSet};
use crate::read_input;


struct Square {
    row: usize,
    column: usize,
}
fn find_sqrt() {

}


fn check_sqrt(s1: &(i32, i32), s2: &(i32, i32), s3: &(i32, i32), s4: &(i32, i32), mapped: HashMap<(i32, i32), HashSet<(i32, i32)>>) -> bool {
    true
}

pub fn part_one(path: &str) -> String {
    let input: Vec<String> = read_input(path);
    let board: Vec<Vec<&str>> = input.iter().map(|line| line.split("").collect()).collect();

    let stopper = String::from("#");

    let cache: Vec<Vec<bool>> = board.iter().map(|line| line.iter().map(|elem| elem.eq(&stopper)).collect()).collect();

    for i in 0..board.len() {
        for j in 0..board[0].len() {
            if cache[i][j] {

            }
        }
    }




    String::from("Hello world")
}