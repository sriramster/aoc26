use std::collections::BTreeSet;
use std::fs;

#[derive(Debug)]
enum Token<'a > {
    Number  {value: &'a str},
    Multiply {value: &'a str},
    Divide  {value: &'a str},
    Replace {value: &'a str},
    Octal {value: &'a str},
    Backspace,
}

fn press(c: u32, t: &Token) -> u32 {
    match t {
        Token::Number{value} => {
            let a = value.trim_matches(['[', ']']);
            if c == 0 { a.parse().unwrap() } else { format!("{c}{a}").parse().unwrap() }
        },
        Token::Multiply{value} => c * value.trim_matches(['[', ']', '*']).parse::<u32>().unwrap(),
        Token::Divide{value} => c / value.trim_matches(['[', ']', '/']).parse::<u32>().unwrap(),
        Token::Replace{value} => {
            let (a, b) = value.trim_matches(['[', ']']).split_once("->").unwrap();
            c.to_string().replace(a, b).parse().unwrap()
        },
        Token::Octal{..} => format!("{c:o}").parse().unwrap(),
        Token::Backspace => c / 10,
    }
}

fn main() {
    let mut tokens: Vec<Token> = vec!();
    let source = fs::read_to_string("ip.txt").unwrap();
    let list = source.trim().split(' ').collect::<Vec<&str>>();

    for entry in list  {
        if entry.contains('*') {
            tokens.push(Token::Multiply{
                value: entry
            });
        } else if entry.contains('/') {
            tokens.push(Token::Divide{
                value: entry
            });
        } else if entry.contains("->") {
            tokens.push(Token::Replace{
                value: entry
            });
        } else if entry.contains("oct") {
            tokens.push(Token::Octal{
                value: entry
            });
        }  else if entry.contains("bksp") {
            tokens.push(Token::Backspace);
        } else {
            tokens.push(Token::Number {
                value: entry
            });
        }
    }

    let numbers: Vec<u32> = tokens.iter().filter_map(|x|
                                                     match x {
                                                         Token::Number{value} => {
                                                             value.trim_matches(['[', ']'])
                                                                 .parse::<u32>()
                                                                 .ok()
                                                         },
                                                         Token::Replace{value} => {
                                                             match value.trim_matches(['[', ']']).split_once("->") {
                                                                 Some(("0", to)) => to.parse::<u32>().ok(),
                                                                 _ => None,
                                                             }
                                                         },
                                                         _ => None,
                                                     }).collect();


    let mut reached: BTreeSet<u32> = BTreeSet::from([0]);
    for a in tokens.iter() {
        for b in &tokens {
            for c in &numbers {
                reached.insert(*c);
                reached.insert(press(*c, a));
                reached.insert(press(press(*c, a), b));
            }
        }
    }

    let mut sum: u32 = 0;
    for j in &reached {
        println!("{:?}", j);
        sum += j;
    }
    println!("count: {}", sum);
}
