use std::fs;
fn main(){

    let input = fs::read_to_string("2026/day_3/day_3.txt").unwrap();
    let mut forest: Vec<Vec<char>> = Vec::new();
    let mut squares = 0;

    for line in input.lines(){
        forest.push(line.chars().collect());
    }

    for y in 0..forest.len(){
        let mut size: usize;
        for x in 0..forest[y].len(){
            
            if forest[y][x] == '#'{
                for x1 in x+1..forest[y].len(){
                    if forest [y][x1] == '#'{
                        size = x1 - x;
                        if y+size < forest.len() && forest[y+size][x] == '#' && forest[y+size][x1] == '#'{
                            squares += 1;
                        }
                    }
                }
            }
            else { continue }
        }
    }
    println!("{squares}")
}