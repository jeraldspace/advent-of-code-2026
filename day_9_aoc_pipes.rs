// Online Rust compiler (editor)
// Write and run Rust online using this editor.

const PUZZ: &str = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

use std::collections::{HashSet, VecDeque};

const NORTH: u8 = 0b1000;
const WEST: u8  = 0b0100; 
const SOUTH: u8 = 0b0010;
const EAST: u8  = 0b0001;

fn pipe_to_mask(ch: char) -> Option<u8> {
    match ch {
        '|' => Some(0b1010),
        '-' => Some(0b0101),
        '7' => Some(0b0110),
        'J' => Some(0b1100),
        'L' => Some(0b1001),
        'F' => Some(0b0011),
        _ => None,
    }
}

fn mask_to_pipe(mask: u8) -> Option<char> {
    match mask {
        0b1010 => Some('|'),
        0b0101 => Some('-'),
        0b0110 => Some('7'),
        0b1100 => Some('J'),
        0b1001 => Some('L'),
        0b0011 => Some('F'),
        _ => None,
    }
}
fn build_grid(input_str: &str) -> Vec<Vec<char>> {
    input_str
        .trim()
        .lines()
        .map(|line| line.trim().chars().collect())
        .collect()
}


fn moves(puzz: &str) -> Vec<i32> {
    let mut missing_array: Vec<(i32, i32)> = Vec::new();
    let mut puzz_grid = build_grid(puzz);

    let max_x = puzz_grid[0].len();
    let max_y = puzz_grid.len();
    let moves_tuple = [(0, 1), (0, -1), (-1, 0), (1, 0)];
    let moves_bit = [NORTH, SOUTH, WEST, EAST];
    let moves_opp_bit = [SOUTH, NORTH, EAST, WEST]

    for i in 0..=max_y - 1 {
        for j in 0..=max_x - 1 {
            if puzz_grid[i][j] == '.' {
                missing_array.push((i as i32, j as i32));
            }
        }
    }

    for r in missing_array {
        let mut queue: VecDeque<((i32, i32))> = VecDeque::from([(r.0, r.1)]);
        let mut pipes_array: Vec<i32> = Vec::new();
        'bfs: while let Some((curr_r, curr_c)) = queue.pop_front() {
            let mut must_open: u8 = 0;
            let mut must_close: u8 = 0;
            for (i, &(dr, dc)) in enumerate(&moves_tuple) {
                let nr = curr_r + dr;
                let nc = curr_c + dc;

                if nr < 0 || nc < 0 || nr >= max_y || nc >= max_x {
                    pipes_array.push(-1)
                }

                let mut my_bit = moves_bit[i]
                if let Some(&is_it) = puzz_grid
                    .get(nr as usize)
                    .and_then(|row| row.get(nc as usize))
                {
                    if is_it == '#' {
                        must_close |= my_bit;
                    } else if is_it == '.' {
                        must_close |= my_bit;
                    } else {
                        if let Some(x) = pipe_to_mask(is_it) {
                            if (x & moves_opp_bit[i]) != 0 {
                                must_open |= my_bit;
                            } else {
                                must_close |= my_bit;
                            }
                        } else {
                            must_close |= my_bit;
                        }
                    }
                } else {
                    // must_close |= my_bit;
                }
            }
        }
    }
}

fn main() {
    moves(PUZZ);
}
