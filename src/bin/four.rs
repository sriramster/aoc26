use std::fs;

fn substring(line: &Vec<u8>, len: usize) -> bool {
    for i in 0..len {
        let mut pos = i;
        let mut start = line[pos];
        while pos < line.len() {
            let cur = line[pos];
            if start == b'?' {
                start = cur;
            } else if cur != b'?' && cur != start {
                return false
            }
            pos += len;
        }
    }
    return true;
}

fn main() {
    let source = fs::read_to_string("ip.txt").unwrap();
    let lines: Vec<&[u8]> = source.lines().map(|line| line.as_bytes()).collect();
    let line: Vec<u8> = lines.into_iter().flatten().copied().collect();
    let mut instructions: usize = 0;
    
    for i in 1..line.len() + 1 {
        if substring(&line, i) {
            instructions += i;
            break;
        }
    }
    println!("Num of instructions = {instructions}");
}
