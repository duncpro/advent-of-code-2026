use std::io::BufRead;

fn main() -> anyhow::Result<()> {
    let input = std::fs::File::open("day1/input.txt")?;
    let mut reader = std::io::BufReader::new(input);
    let mut buf = String::new();

    let mut freq_table = std::collections::HashMap::<u64, u64>::new();
    
    loop {
        let byte_count = reader.read_line(&mut buf)?;
        if byte_count == 0 { break; }
        let id = buf.trim().parse::<u64>()?;
        let mut freq = freq_table.get(&id).copied().unwrap_or(0u64);
        freq += 1;
        freq_table.insert(id, freq);
        buf.clear();
    }

    Ok(())
}
