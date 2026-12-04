use std::collections::HashMap;
use std::fs;

fn main(){
    let mut id = HashMap::<u32, u16>::new();
    
    let list = fs::read_to_string("2026/day_1/day_1.txt").unwrap();

    for line in list.lines(){
        let number: u32 = line.parse().unwrap();
        *id.entry(number).or_insert(0) += 1;
    }

    let mut pairs: Vec<(&u32, &u16)> = id.iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(&a.1));
    let top3 = &pairs[..3.min(pairs.len())];

    // This is the part 1 answer
    let mult = top3[0].0 * top3[1].0 * top3[2].0;

    //Sorting by the least common ones
    pairs.sort_by(|a, b| a.1.cmp(&b.1));
    let bot3 = &pairs[..3.min(pairs.len())];

    // This is the part 2 answer
    let multbot = bot3[0].0 * bot3[1].0 * bot3[2].0;

    print!("answer for part 1: {mult} \n");
    print!("answer for part 2: {multbot} \n")
}
