struct Grid {
    data: Vec<u8>,
    width: usize,
    height: usize,
}

impl Grid {
    fn from_string(input: String) -> Self {
        let data = input.into_bytes();
        let width = data.iter().position(|&b| b == b'\n').unwrap_or(data.len());
        let height = (data.len() + 1) / (width + 1);
        Grid {
            data,
            width,
            height,
        }
    }

    fn get(&self, x: usize, y: usize) -> Option<u8> {
        if x < self.width && y < self.height {
            Some(self.data[y * (self.width + 1) + x])
        } else {
            None
        }
    }

    fn print(&self) {
        print!("{}", String::from_utf8_lossy(&self.data));
    }
}

fn count_squares(grid: &Grid) -> i32 {
    let mut square_count = 0;
    for y in 0..grid.height {
        for x in 0..grid.width {
            let char: u8 = grid.get(x, y).unwrap();
            if char == b'.' {
                continue;
            }
            let mut square_size = 1;

            loop {
                if y + square_size >= grid.height || x + square_size >= grid.width {
                    break;
                }
                if grid.get(x + square_size, y).unwrap() == b'#'
                    && grid.get(x, y + square_size).unwrap() == b'#'
                    && grid.get(x + square_size, y + square_size).unwrap() == b'#'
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
    let grid = Grid::from_string(contents);
    let answer = count_squares(&grid);
    grid.print();
    println!("Answer: {}", answer);
}
