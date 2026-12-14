// Online Rust compiler (editor)
// Write and run Rust online using this editor.

use std::collections::VecDeque;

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

const NORTH: u8 = 0b1000;
const WEST: u8 = 0b0100;
const SOUTH: u8 = 0b0010;
const EAST: u8 = 0b0001;

const ALL_MASKS: [u8; 6] = [
    0b1010, // '|'
    0b0101, // '-'
    0b0110, // '7'
    0b1100, // 'J'
    0b1001, // 'L'
    0b0011, // 'F'
];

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

fn solve_traces(puzz: &str) -> Vec<Vec<char>> {
    let mut puzz_grid = build_grid(puzz);
    let max_y = puzz_grid.len() as i32;
    let max_x = puzz_grid[0].len() as i32;

    let moves_tuple = [(-1, 0), (1, 0), (0, -1), (0, 1)];
    let moves_bit = [NORTH, SOUTH, WEST, EAST];
    let moves_opp_bit = [SOUTH, NORTH, EAST, WEST];

    let mut queue: VecDeque<(i32, i32)> = VecDeque::new();
    for r in 0..max_y {
        for c in 0..max_x {
            if puzz_grid[r as usize][c as usize] == '.' {
                queue.push_back((r, c));
            }
        }
    }

    while let Some((curr_r, curr_c)) = queue.pop_front() {
        if puzz_grid[curr_r as usize][curr_c as usize] != '.' {
            continue;
        }

        let mut must_open: u8 = 0;
        let mut must_close: u8 = 0;

        for (i, &(dr, dc)) in moves_tuple.iter().enumerate() {
            let nr = curr_r + dr;
            let nc = curr_c + dc;
            let my_bit = moves_bit[i];

            if nr < 0 || nc < 0 || nr >= max_y || nc >= max_x {
                must_close |= my_bit;
                continue;
            }

            let neighbor = puzz_grid[nr as usize][nc as usize];
            if neighbor == '#' {
                must_close |= my_bit;
            } else if neighbor == '.' {
                // do noting
            } else if let Some(n_mask) = pipe_to_mask(neighbor) {
                if (n_mask & moves_opp_bit[i]) != 0 {
                    must_open |= my_bit;
                } else {
                    must_close |= my_bit;
                }
            }
        }

        let matches: Vec<u8> = ALL_MASKS
            .iter()
            .copied()
            .filter(|&m| (m & must_open) == must_open && (m & must_close) == 0)
            .collect();

        if matches.len() == 1 {
            puzz_grid[curr_r as usize][curr_c as usize] = mask_to_pipe(matches[0]).unwrap();

            for &(dr, dc) in &moves_tuple {
                let nr = curr_r + dr;
                let nc = curr_c + dc;
                if nr >= 0
                    && nc >= 0
                    && nr < max_y
                    && nc < max_x
                    && puzz_grid[nr as usize][nc as usize] == '.'
                {
                    queue.push_back((nr, nc));
                }
            }
        }
    }

    puzz_grid
}

fn main() {
    let solved = solve_traces(PUZZ);
    for row in &solved {
        let line: String = row.iter().collect();
        println!("{}", line);
    }
}
