// Online Rust compiler (editor)
// Write and run Rust online using this editor.
fn resolve_char(seed: &[char], mut pos: u128) -> char {
    let seed_length = seed.len() as u128;

    while pos >= seed_length {
        let offset = pos - seed_length;
        let k = (1 + (1 + 8 * offset).isqrt()) / 2;

        let dest_start = seed_length + (k * (k - 1)) / 2;
        let dest_end = dest_start + k - 1;
        pos = (k - 1) + (dest_end - pos);
    }

    seed[pos as usize]
}

fn generator(seed: &str, p_start: u128, p_length: u128) -> String {
    let seed_chars: Vec<char> = seed.chars().collect();

    (p_start - 1..p_start - 1 + p_length)
        .map(|i| resolve_char(&seed_chars, i))
        .collect()
    // let max_length = p_start + p_length;
    // let mut index = 0;
    // let mut pointer_start = 0;

    // let mut seed_arr: Vec<char> = seed.chars().collect();
    // while seed_arr.len() <= max_length {
    //     let prev_len = seed_arr.len();
    //     seed_arr.extend_from_within(index..=pointer_start);
    //     seed_arr[prev_len..].reverse();

    //     index += 1;
    //     pointer_start += 2;
    // }
    // // seed_arr.into_iter().collect()
    // seed_arr[p_start-1..=max_length-2].iter().collect()
}


fn main() {
    println!("{}", generator("gsvckrtf", 100000000001476, 16));
    // println!("{}", generator("abcde", 100000000000060, 8));
}
