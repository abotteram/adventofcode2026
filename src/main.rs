mod day1;
mod day2;
mod day3;
mod day4;

use std::{env, fs};

fn main() {
    let args: Vec<String> = env::args().collect();

    let day: String = args[1].parse().expect("Expected a string.");
    let file_path = &args[2];
    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");

    println!("In file {file_path}");

    match day.as_str() {
        "1_1" => day1::day1_1(contents),
        "1_2" => day1::day1_2(contents),
        "2_1" => day2::day2_1(contents),
        "2_2" => day2::day2_2(contents),
        "3_1" => day3::day3_1(contents),
        "3_2" => day3::day3_2(contents),
        "4_1" => day4::day4_1(contents),
        _ => panic!("NOPE"),
    }
}
