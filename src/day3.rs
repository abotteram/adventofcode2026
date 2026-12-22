struct Grid {
    data: Vec<u8>,
    width: usize,
    height: usize,
}

#[derive(Clone, Copy)]
struct Vec2D {
    x: isize,
    y: isize,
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

    fn get(&self, location: Vec2D) -> Option<u8> {
        if location.x >= 0
            && (location.x as usize) < self.width
            && location.y >= 0
            && (location.y as usize) < self.height
        {
            Some(self.data[(location.y as usize) * (self.width + 1) + (location.x as usize)])
        } else {
            None
        }
    }

    fn print(&self) {
        print!("{}", String::from_utf8_lossy(&self.data));
    }
}

impl Vec2D {
    fn rotate_90_clockwise(&mut self) {
        (self.x, self.y) = (-self.y, self.x);
    }
}

fn count_squares(grid: &Grid) -> i32 {
    let mut square_count = 0;
    for y in 0..grid.height {
        for x in 0..grid.width {
            if grid.get(Vec2D { x: x as isize, y: y as isize }).unwrap() == b'.' {
                continue;
            }
            let mut square_size = 1;

            loop {
                if y + square_size >= grid.height || x + square_size >= grid.width {
                    break;
                }

                if is_square(
                    grid,
                    x,
                    y,
                    Vec2D {
                        x: square_size as isize,
                        y: 0,
                    },
                ) {
                    square_count += 1;
                }

                square_size += 1;
            }
        }
    }

    return square_count;
}

fn count_squares_rotated(grid: &Grid) -> i32 {
    let mut square_count = 0;
    for y in 0..grid.height {
        for x in 0..grid.width {
            if grid.get(Vec2D { x: x as isize, y: y as isize }).unwrap() == b'.' {
                continue;
            }
            // Only search the bottom right of the tree, including the same row, excluding the same column. * = search
            //
            // . . . . . 
            // . # * * * 
            // . . * * *
            // . . * * *
            for dx in 1..(grid.width - x) {
                for dy in 0..(grid.height - y) {
                    if is_square(grid, x, y, Vec2D { x: dx as isize, y: dy as isize }) {
                        square_count += 1;
                    }
                }
            }
        }
    }
    square_count
}

fn is_square(grid: &Grid, x: usize, y: usize, vec: Vec2D) -> bool {
    let mut loc = Vec2D {
        x: x as isize,
        y: y as isize,
    };
    let mut vec = vec;
    for _corner in 0..4 {
        if grid.get(loc).unwrap_or(b'.') == b'.' {
            return false;
        }
        loc.x += vec.x;
        loc.y += vec.y;
        vec.rotate_90_clockwise();
    }
    true
}

pub fn day3_1(contents: String) {
    let grid = Grid::from_string(contents);
    let answer = count_squares(&grid);
    grid.print();
    println!("\nAnswer: {}", answer);
}

pub fn day3_2(contents: String) {
    let grid = Grid::from_string(contents);
    let answer = count_squares_rotated(&grid);
    grid.print();
    println!("\nAnswer: {}", answer);
}
