use std::{collections::HashMap, fs};

fn main(){
    let programline= fs::read_to_string("2026/day_2/day_2.txt").unwrap();
    
    part1(&programline);
    part2(&programline);
}

fn part1(programline: &String){
        let mut pos: u32 = 0;
        let mut totaldistance: u32 = 0;
        for command in programline.chars(){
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

    println!("answer: {totaldistance}");
}

fn part2(programline: &String){
    let mut totaldistance: u32 = 0;
    let mut skipped = 0;
    let mut commands: HashMap<char, u32> = HashMap::new();
    let colors: [char; 6] = ['r', 'v', 'b', 'g', 'y', 'o'];

    for command in programline.chars(){
        *commands.entry(command).or_insert(0) += 1;
    }

    for i in 0..6{
        let color_count = commands.get(&colors[i]).copied().unwrap_or(0);
        if color_count == 0{
            skipped += 1;
            continue;
        }
        
        if i == 0{
            totaldistance += 6 * color_count;
        }
        else{
            totaldistance += (5 - skipped) + 6 * (color_count - 1);
        }

        skipped = 0;
    }

    println!("part 2 answer: {totaldistance}")
}
