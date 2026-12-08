use std::collections::{HashSet, VecDeque};

const MAX_STEP: i32 = 3;

fn to_octal_int(mut n: u32) -> u32 {
    let mut octal = 0;
    let mut place = 1;
    while n > 0 {
        octal += (n % 8) * place;
        n /= 8;
        place *= 10;
    }
    octal
}

fn ops(ehe: &str, val: u32) -> u32 {
    let mut res = 0;
    let mut temp_res = 0;
    let numbers: Vec<u32> = ehe
        .split(|c: char| !c.is_ascii_digit())
        .filter_map(|s| s.parse::<u32>().ok())
        .collect();

    if ehe.contains("*") {
        temp_res = val * numbers[0];
        if !(0..=9999).contains(&temp_res) {
            res = val;
        }else {
            res = temp_res;
        }
    } else if ehe.contains("/") {
        temp_res = val / numbers[0];
        if !(0..=9999).contains(&temp_res) {
            res = val;
        }else {
            res = temp_res;
        }
    } else if ehe.contains("->") {
        temp_res = val
            .to_string()
            .replace(&numbers[0].to_string(), &numbers[1].to_string())
            .parse::<u32>()
            .unwrap_or(val);
        if !(0..=9999).contains(&temp_res) {
            res = val;
        }else {
            res = temp_res;
        }
    } else if ehe.contains("oct") {
        temp_res = to_octal_int(val);
        if !(0..=9999).contains(&temp_res) {
            res = val;
        }else {
            res = temp_res;
        }
    } else if ehe.contains("bksp") {
        temp_res = val / 10;
        if !(0..=9999).contains(&temp_res) {
            res = val;
        }else {
            res = temp_res;
        }
    } else {
        temp_res = val * 10 + numbers[0];
        if !(0..=9999).contains(&temp_res) {
            res = val;
        }else {
            res = temp_res;
        }
        
    }
    res
}

fn aggrianoe(puzz: &str) -> u32 {
    // let mut queue: VecDeque<(u32, i32)> = VecDeque::from([(0, 0)]);
    let mut queue: VecDeque<(u32)> = VecDeque::from([0]);
    let puzz_array: Vec<&str> = puzz.split_whitespace().collect();
    let mut numbers: HashSet<u32> = HashSet::from([0]);

    while !queue.is_empty() {
        // let (curr_sum, curr_step) = queue.pop_front().unwrap();
        let (curr_sum) = queue.pop_front().unwrap();

        // if curr_step == MAX_STEP {
        //     continue;
        // } else {
        //     for i in &puzz_array {
        //         let next_sum = ops(i, curr_sum);
        //         queue.push_back((next_sum, curr_step + 1));
        //         numbers.insert(next_sum);
        //     }
        // }
        for i in &puzz_array {
            let next_sum = ops(i, curr_sum);
            // queue.push_back((next_sum, curr_step + 1));
            if numbers.insert(next_sum) {
              queue.push_back(next_sum);
            }
        }
    }

    numbers.iter().sum()
}

fn main() {
    let input = "[bksp] [0->3] [*6] [7] [oct] [*8] [1] [1->9] [/2]";
    println!("{}", aggrianoe(input));
}
