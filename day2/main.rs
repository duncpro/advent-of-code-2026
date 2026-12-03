use std::io::BufRead;
use std::io::Read;

fn main() -> anyhow::Result<()> {
    let lut = build_lut();
    let input = std::fs::File::open("day2/input.txt")?;
    let reader = std::io::BufReader::new(input);
    let mut curr_pos = 'r' as usize;
    let mut total_dist = 0;
    for byte in reader.bytes() {
        let destin = byte? as usize;
        let dist = calc_distance(curr_pos, destin, &lut);
        total_dist += dist;
        curr_pos = destin;
    }
    println!("Answer: {}", total_dist);
    Ok(())
}

fn build_lut() -> std::vec::Vec<i32> {
    let mut vec = vec![0i32; 256];
    vec['r' as usize] = 1;
    vec['o' as usize] = 2;
    vec['y' as usize] = 3;
    vec['g' as usize] = 4;
    vec['b' as usize] = 5;
    vec['v' as usize] = 6;
    return vec;
}

fn calc_distance(a: usize, b: usize, lut: &[i32]) -> i32 {
    let idx_a = lut[a];
    let idx_b = lut[b];
    
    if idx_a < idx_b {
        idx_b - idx_a
    } else {
        idx_b + (6 - idx_a)        
    }
}
