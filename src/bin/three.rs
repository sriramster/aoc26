use std::fs;

fn main() {
    let mut treeidx: Vec<usize> = vec![];
    let mut num_of_squares: usize = 0;
    let mut width: usize = 0;
    let source = fs::read_to_string("ip.txt").unwrap();
    let mut chars: Vec<char> = vec!();
    
    for line in source.lines() {
        chars.extend(line
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect::<Vec<char>>());

        width = line.len(); // no error handling here.
    }

    if chars.len() == 0 {
        println!("Empty input");
        return;
    }

    // Active site calculation
    for (idx, c) in chars.iter().enumerate() {
        if *c == '#' {
            treeidx.push(idx);
        }
    }

    // Closure to build the neighbours
    let check_next = |cur_r: usize, slice: &[usize]| -> Vec<Option<(usize, usize)>> {
        let mut res: Vec<Option<(usize, usize)>> = vec!();
        for j in slice {
            let r = j / width;
            if r == cur_r {
                res.push(Some((r, j % width)));
            }
        }
        res
    };

    // Closure to do 2D to flat index.
    let vec_idx = |i:usize, j:usize| -> usize {
        i * width + j
    };

    for (idx, v) in treeidx.iter().enumerate() {
        let cur_r = v / width;
        let cur_c = v % width;
        
        if cur_r < width - 1 {
            let v = check_next(cur_r, &treeidx[idx + 1..]); // Gets the active sites
            if v.len() != 0 {
                for val in v {
                    match val {
                        Some(vv) => {
                            let side = ((vv.1 - cur_c).pow(2) + (vv.0 - cur_r).pow(2)).isqrt();
                            let n_idx = vec_idx(cur_r + side, cur_c); // next_idx
                            let nn_idx = vec_idx(vv.0 + side, vv.1); // next_next_idx
                            
                            if treeidx.contains(&n_idx) && treeidx.contains(&nn_idx) {
                                num_of_squares += 1;
                            }
                        }
                        _ => continue,
                    }
                }
            }
        }
    }
    println!("Number of squares = {num_of_squares}");
}
