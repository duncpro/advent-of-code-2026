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

    let mut heap = std::collections::BinaryHeap::<HeapItem>::new();

    for (id, freq) in &freq_table {
        heap.push(HeapItem { id: *id, freq: *freq });
        while heap.len() > 3 {
            heap.pop();
        }
    } 

    let mut product = 1u64;

    for item in heap {
        product *= item.id;
    }

    println!("{}", product);

    Ok(())
}

#[derive(Clone, Copy)]
struct HeapItem {
    id: u64,
    freq: u64
}

impl Ord for HeapItem {
    fn cmp(&self, other: &HeapItem) -> std::cmp::Ordering {
        self.freq.cmp(&other.freq).reverse()
    }
}

impl PartialOrd for HeapItem {
    fn partial_cmp(&self, other: &HeapItem) -> Option<std::cmp::Ordering> {
        Some(self.freq.partial_cmp(&other.freq)?.reverse())
    }
}

impl std::cmp::PartialEq for HeapItem {
    fn eq(&self, other: &HeapItem) -> bool {
        self.freq == other.freq
    }
}

impl std::cmp::Eq for HeapItem {}
