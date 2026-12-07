use std::fs::File;
use std::io::{BufRead, BufReader};
use std::collections::HashMap;

fn main() -> Result<(), Box<dyn std::error::Error + 'static>> {
    let file = File::open("input.txt")?;
    let reader = BufReader::new(file);
    let mut counts = HashMap::new();
    for line in reader.lines() {
        let line = line?;
        let i = line.trim().parse::<i32>();
        *counts.entry(i?).or_insert(0) += 1;
    }

    let mut sorted: Vec<_> = counts.into_iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(&a.1));
    let mut prod: i32 = 1;
    for i in sorted.iter().take(3) {
        prod = prod * i.0;
    }

    println!("{:?}", prod);
    Ok(())
}
