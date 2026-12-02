use std::io::BufRead;

fn main() -> anyhow::Result<()> {
    let input = std::fs::File::open("day1/input.txt")?;
    let mut reader = std::io::BufReader::new(input);
    let mut buf = String::new();
    
    loop {
        let byte_count = reader.read_line(&mut buf)?;
        if byte_count == 0 { break; }
        
        buf.clear();
    }

    Ok(())
}
