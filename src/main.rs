use advent_of_code_2026::days::day01;
use advent_of_code_2026::days::day02;
fn main() {
    let day: u8 = std::env::args().nth(1).expect("No day specified").parse().expect("Day specified");

    match day {
        11 => {
            let output = day01::part_one("src/input/day01/part1.txt");
            println!("Answer [{}]", output);
        },


        12 => {
            let output = day01::part_two("src/input/day01/part1.txt");
            println!("Answer [{}]", output);
        },

        20 => {
            let output = day02::part_one("src/input/day02/test.txt");
            println!("Answer [{}]", output);
        },

        21 => {
            let output = day02::part_one("src/input/day02/part1.txt");
            println!("Answer [{}]", output);
        },


        220 => {
            let output = day02::part_two("src/input/day02/test.txt");
            println!("Answer [{}]", output);
        },

        22 => {
            let output = day02::part_two("src/input/day02/part1.txt");
            println!("Answer [{}]", output);
        }
        other => eprint!("Error: Unrecognized day {}", day)
    }
}
