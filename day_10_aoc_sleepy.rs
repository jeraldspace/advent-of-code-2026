// Online Rust compiler (editor)
// Write and run Rust online using this editor.
const PUZZ: &str = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################";

use std::collections::{HashSet, VecDeque};

fn build_grid(input_str: &str) -> Vec<Vec<char>> {
    input_str
        .trim()
        .lines()
        .map(|line| line.trim().chars().collect())
        .collect()
}
 
fn moves(puzz: &str) -> u32 {
    let mut queue: VecDeque<(u32, u32), > = VecDeque::from([(0, 0), 0]);
    let puzz_grid = build_grid(&puzz);
    let max_x = puzz_grid[0].len();
    let max_y = puzz_grid.len();
    let moves_tuple = [(0,1),(0,-1),(-1, 0),(1, 0)];
    
    while !queue.is_empty() {

        for i in moves_tuple {
            dx = 
            dy = 
            if 
        }
        
    }
    

    // while 
    // // u d l r
  

    // queue 

    
    0
}

fn main() {
    let puzz_arr: Vec<&str> = PUZZ.split("\n\n").collect();
    let mut moves_cost = 0;
    for pr in &puzz_arr {
        moves_cost *= moves(&pr);
    }
    println!("{}", moves_cost);
}
