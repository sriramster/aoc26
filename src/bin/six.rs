use std::fs;
use std::collections::HashMap;
use std::collections::{HashMap, VecDeque};

#[derive(Debug)]
struct Conn {
    id: u32,
    links: Vec<u32>,
    no_of_conns: u32,
}

impl Conn {
    pub fn new(id: u32) -> Self {
        Conn {
            id: id,
            links: vec!(),
            no_of_conns: 0,
        }
    }

    pub fn add_conn(&mut self) {
        self.no_of_conns += 1;
    }

    pub fn add_links(&mut self, links: Vec<u32>) {
        self.links = links.clone();
        self.no_of_conns += links.len() as u32;
    }
}

fn find_conn(id: u32, conn: &Vec<Conn>) -> Option<usize> {
    for (idx, obj) in conn.iter().enumerate() {
        if obj.id == id {
            return Some(idx);
        }
    }
    None
}

fn find_center(map: &Vec<Conn>) -> u32 {
    let mut adj: HashMap<u32, Vec<u32>> = HashMap::new();
    for c in map {
        for &l in &c.links {
            adj.entry(c.id).or_default().push(l);
            adj.entry(l).or_default().push(c.id);
        }
    }

    let mut far: HashMap<u32, u32> = HashMap::new();
    for corner in map.iter().filter(|c| c.no_of_conns == 2) {
        let mut dist: HashMap<u32, u32> = HashMap::from([(corner.id, 0)]);
        let mut q = VecDeque::from([corner.id]);
        while let Some(u) = q.pop_front() {
            for &v in &adj[&u] {
                if !dist.contains_key(&v) {
                    dist.insert(v, dist[&u] + 1);
                    q.push_back(v);
                }
            }
        }
        for (id, d) in dist {
            let e = far.entry(id).or_insert(0);
            *e = (*e).max(d);
        }
    }
    *far.iter().min_by_key(|(_, &d)| d).unwrap().0
}

fn main() {
    let source = fs::read_to_string("ip.txt").unwrap();
    let mut connmap: Vec<Conn> = vec!();
    
    for line in source.lines() {
        if line.contains('-') {
            let (a, b) = line.trim().split_once('-').unwrap();

            let i = a.parse::<u32>().unwrap();
            let parts: Vec<u32> = b
                .split(',')
                .map(|s| s.trim().parse::<u32>().unwrap())
                .collect();

            for p in &parts {
                match find_conn(*p, &connmap) {
                    Some(idx) => {
                        connmap[idx].add_conn();
                    },
                    None => {
                        let mut n = Conn::new(*p);
                        n.add_conn();
                        connmap.push(n);
                    }
                }
            }

            match find_conn(i, &connmap) {
                Some(idx) => {
                    connmap[idx].add_links(parts);
                }
                None => {
                    let mut n = Conn::new(i);
                    n.add_links(parts);
                    connmap.push(n);
                }
            }
        }
    }

    find_center(&conn);
}
