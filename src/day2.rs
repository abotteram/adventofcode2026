use std::cmp::Ordering;
const PATH: &str = "roygbv";
const REVERSED_PATH: &str = "rvbgyo";

pub fn day2_1(contents: String) {
    let mut current_path_index: u32 = 0;
    let mut distance: u32 = 0;

    for c in contents.chars() {
        let path_index = PATH.find(c).unwrap() as u32;

        distance += match path_index.cmp(&current_path_index) {
            Ordering::Greater => path_index - current_path_index,
            Ordering::Equal => 6,
            Ordering::Less => 6 - current_path_index + path_index,
        };

        current_path_index = path_index;
    }

    println!("{}", distance);
}

pub fn day2_2(contents: String) {
    let mut char_vec: Vec<char> = contents.chars().collect();
    char_vec.sort_by(|a, b| {
        REVERSED_PATH
            .find(*a)
            .unwrap()
            .cmp(&REVERSED_PATH.find(*b).unwrap())
    });
    day2_1(char_vec.iter().collect::<String>());
}
