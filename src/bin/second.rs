use std::fs;

const SEQUENCE:&str = "roygbv";

fn main() -> Result<(), Box<dyn std::error::Error + 'static>> {
    let source = fs::read_to_string("input3.txt").unwrap()
        .trim()
        .chars()
        .collect::<Vec<char>>();

    println!("{:?}", source.len());
    let mut sum = 0;
    let mut cur = 0;

    for c in source {
        let dst = SEQUENCE.find(c).unwrap();
        let mut w = 0;
        if dst <= cur {
            w = SEQUENCE.len() - cur + dst;
        } else {
            w = dst - cur;
        }
        sum += w;
        cur = dst;
    }
    println!("{:?}", sum);

    Ok(())
}
