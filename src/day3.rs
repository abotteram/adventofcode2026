pub fn print_map(map: Vec<Vec<char>>) {
    for x in map {
        for y in x {
            print!("{}", y);
        }
        print!("\n");
    }
}

pub fn count_squares(map: Vec<Vec<char>>) -> i32 {
    let mut square_count = 0;
    for y in 0..map.len() {
        for x in 0..map[y].len() {
            let char = map[y][x];
            if char == '.' {
                continue;
            }
            let mut square_size = 1;

            loop {
                if y + square_size >= map.len() || x + square_size >= map[y].len() {
                    break;
                }
                if map[y][x + square_size] == '#'
                    && map[y + square_size][x] == '#'
                    && map[y + square_size][x + square_size] == '#'
                {
                    square_count += 1;
                }

                square_size += 1;
            }
        }
    }

    return square_count;
}

pub fn day3_1(contents: String) {
    let rows: Vec<&str> = contents.split('\n').collect();
    let length = rows.len();
    let mut map = vec![vec!['.'; length]; length];

    for x in 0..length {
        for y in 0..length {
            map[y][x] = rows[y].chars().nth(x).unwrap();
        }
    }

    let answer = count_squares(map);
    println!("Answer: {}", answer);
}
