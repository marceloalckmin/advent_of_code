use std::fs;

fn main(){
    let mut pos: u32 = 0;
    let mut totaldistance: u32 = 0;
    let programline= fs::read_to_string("2026/day_2.txt");
    
    for command in programline.unwrap().chars(){
        let target = match command{
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("unknown command")
        };
        let dist = (target + 6 - pos)%6;
        let dist = if dist == 0 { 6 } else { dist };

        totaldistance += dist;
        pos = (pos + dist)%6;
    }

    println!("answer: {totaldistance}")
}

fn part2(){
    
}