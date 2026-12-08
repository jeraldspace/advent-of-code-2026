// fn robot(puzz: &str) -> i32 {
//     let pattern = "roygbv".repeat(1200);

//     let mut numbers: Vec<i32> = Vec::new();
//     let mut start_index = 0;

//     for p in puzz.chars() {
//         let mut steps = if start_index == 0 { 0 } else { 1 };
//         for (index, item) in pattern.chars().enumerate().skip(start_index) {
//             if p == 'r' && index == 0 {
//                 steps = 1;
//                 continue;
//             }
//             if item == p {
//                 numbers.push(steps);
//                 start_index = index + 1;
//                 break;
//             } else {
//                 steps += 1;
//             }
//         }
//     }

//     let total: i32 = numbers.iter().sum();
//     println!("{:?}", numbers);
//     total
// }

fn color_to_idx(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Invalid color: {}", c),
    }
}

fn robot2(puzz: &str) -> i32 {
    let mut counts = [0; 6];
    for c in puzz.trim().chars() {
        counts[color_to_idx(c)] += 1;
    }

    let mut curr = 0;
    let mut total_distance = 0;

    for _ in 0..puzz.trim().len() {
        for dist in (1..=6).rev() {
            let next_color = (curr + dist) % 6;
            if counts[next_color] > 0 {
                counts[next_color] -= 1;
                total_distance += dist;
                curr = next_color;
                break;
            }
        }
    }

    total_distance
}
fn main() {
    // println!("{}", robot_part2("rybryb"));
    // println!("{}", robot_part2("vrvbvg"));
    // println!("{}", robot_part2("groovyyoyo"));
    // println!("{}", robot_part2("roygbvroygbvroygbv"));

    let puzzle_input = "oyoyryrrboorybovvyyrvvovryorvrbovoryovyvrryyyovrrovvryrorborobovoooyvybvrrbvvrrrobvvoooyorvbroyrryoboyvorvoyoyvrrvyroorvrrrovorvrrvrrrrrvbovbrvbyoryorrrorvbyoyvroororrroooobyrbrrobrvrrrrvooorobvrrovrovooryvyoobvvvrvvvyyroovrovrvbvrovbbyrrrorrbbvorbovyoovvbyoyyovrrrrbrvyrvyrvorrvryrorrrrvbrrvoryvrovyooyrvryrorbovrrvbryryoroboyooroooyyryorrvvryvooyovoboyovyryryyybyovrrvovooryyrryoboybvorrvrbbyvoyorovooyrobyrrryyooovvorvbobbryrrvvvorbrbvoorbrooroovboryvoryyyryobybbrrovoyvoryryrryrooooooyyrvvrvrrooovrvvryvyvrvoyorvyrbbbroyoyoooyroyyyoooryrryvryryvybrrrrbovvborvyyyvrvbvyyybyryryoyvvorvooooboorrooorrryvobbboyorrybrorvoyrrvryvoyrorboyryovoyoooorryrovrvvrrvrboobrvrvrvroobybyrryorvybvoyovrybyrroovrovrrovbyoroorvyvooooyrrooyovrrvborooroyyovbrroyvrbvyyvyoryyoovovoybrobryorovroyoorbvbyvyyrryorboyovoovybororrryvovvoryovoororvvryrrobrovyvovryvyovoryrryrvvvvybyrbyvvvybrrrrborororrrvvyvvorrybvvbyoyrrovrvvorvbrorrovrvrvoorovyvbyrbyboybbovorvborroovbryorvrrorrbvovororyrvyroovooyrbyvyrvvyrvryrvoyvoyyyrovvybyyrobrrrvrvyoorrbvrvyobbyvvyoyoyvryorrrororryvoryyoyvvvbvybrrybo";
    println!("{}", robot_part2(puzzle_input));
}
