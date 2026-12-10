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
                let c = *c;
                let (x, j) = match (a, b) {
                    (Token::Number{value: val1}, Token::Number{value: val2}) => {
                        let x: u32 = if c == 0 { val1.trim_matches(['[', ']']).parse().unwrap() } else { format!("{}{}", c, val1.trim_matches(['[', ']'])).parse().unwrap() };
                        let y: u32 = if x == 0 { val2.trim_matches(['[', ']']).parse().unwrap() } else { format!("{}{}", x, val2.trim_matches(['[', ']'])).parse().unwrap() };
                        (x, y)
                    },
                    (Token::Number{value: val1}, Token::Multiply{value: val2}) => {
                        let x: u32 = if c == 0 { val1.trim_matches(['[', ']']).parse().unwrap() } else { format!("{}{}", c, val1.trim_matches(['[', ']'])).parse().unwrap() };
                        let y = x * val2.trim_matches(['[', ']', '*']).parse::<u32>().unwrap();
                        (x, y)
                    },
                    (Token::Number{value: val1}, Token::Divide{value: val2}) => {
                        let x: u32 = if c == 0 { val1.trim_matches(['[', ']']).parse().unwrap() } else { format!("{}{}", c, val1.trim_matches(['[', ']'])).parse().unwrap() };
                        let y = x / val2.trim_matches(['[', ']', '/']).parse::<u32>().unwrap();
                        (x, y)
                    },
                    (Token::Number{value: val1}, Token::Replace{value: val2}) => {
                        let x: u32 = if c == 0 { val1.trim_matches(['[', ']']).parse().unwrap() } else { format!("{}{}", c, val1.trim_matches(['[', ']'])).parse().unwrap() };
                        let y: u32 = { let (from, to) = val2.trim_matches(['[', ']']).split_once("->").unwrap(); x.to_string().replace(from, to).parse().unwrap() };
                        (x, y)
                    },
                    (Token::Number{value: val1}, Token::Octal{..}) => {
                        let x: u32 = if c == 0 { val1.trim_matches(['[', ']']).parse().unwrap() } else { format!("{}{}", c, val1.trim_matches(['[', ']'])).parse().unwrap() };
                        let y: u32 = format!("{:o}", x).parse().unwrap();
                        (x, y)
                    },
                    (Token::Number{value: val1}, Token::Backspace) => {
                        let x: u32 = if c == 0 { val1.trim_matches(['[', ']']).parse().unwrap() } else { format!("{}{}", c, val1.trim_matches(['[', ']'])).parse().unwrap() };
                        let y = x / 10;
                        (x, y)
                    },

                    (Token::Multiply{value: val1}, Token::Number{value: val2}) => {
                        let x = c * val1.trim_matches(['[', ']', '*']).parse::<u32>().unwrap();
                        let y: u32 = if x == 0 { val2.trim_matches(['[', ']']).parse().unwrap() } else { format!("{}{}", x, val2.trim_matches(['[', ']'])).parse().unwrap() };
                        (x, y)
                    },
                    (Token::Multiply{value: val1}, Token::Multiply{value: val2}) => {
                        let x = c * val1.trim_matches(['[', ']', '*']).parse::<u32>().unwrap();
                        let y = x * val2.trim_matches(['[', ']', '*']).parse::<u32>().unwrap();
                        (x, y)
                    },
                    (Token::Multiply{value: val1}, Token::Divide{value: val2}) => {
                        let x = c * val1.trim_matches(['[', ']', '*']).parse::<u32>().unwrap();
                        let y = x / val2.trim_matches(['[', ']', '/']).parse::<u32>().unwrap();
                        (x, y)
                    },
                    (Token::Multiply{value: val1}, Token::Replace{value: val2}) => {
                        let x = c * val1.trim_matches(['[', ']', '*']).parse::<u32>().unwrap();
                        let y: u32 = { let (from, to) = val2.trim_matches(['[', ']']).split_once("->").unwrap(); x.to_string().replace(from, to).parse().unwrap() };
                        (x, y)
                    },
                    (Token::Multiply{value: val1}, Token::Octal{..}) => {
                        let x = c * val1.trim_matches(['[', ']', '*']).parse::<u32>().unwrap();
                        let y: u32 = format!("{:o}", x).parse().unwrap();
                        (x, y)
                    },
                    (Token::Multiply{value: val1}, Token::Backspace) => {
                        let x = c * val1.trim_matches(['[', ']', '*']).parse::<u32>().unwrap();
                        let y = x / 10;
                        (x, y)
                    },

                    (Token::Divide{value: val1}, Token::Number{value: val2}) => {
                        let x = c / val1.trim_matches(['[', ']', '/']).parse::<u32>().unwrap();
                        let y: u32 = if x == 0 { val2.trim_matches(['[', ']']).parse().unwrap() } else { format!("{}{}", x, val2.trim_matches(['[', ']'])).parse().unwrap() };
                        (x, y)
                    },
                    (Token::Divide{value: val1}, Token::Multiply{value: val2}) => {
                        let x = c / val1.trim_matches(['[', ']', '/']).parse::<u32>().unwrap();
                        let y = x * val2.trim_matches(['[', ']', '*']).parse::<u32>().unwrap();
                        (x, y)
                    },
                    (Token::Divide{value: val1}, Token::Divide{value: val2}) => {
                        let x = c / val1.trim_matches(['[', ']', '/']).parse::<u32>().unwrap();
                        let y = x / val2.trim_matches(['[', ']', '/']).parse::<u32>().unwrap();
                        (x, y)
                    },
                    (Token::Divide{value: val1}, Token::Replace{value: val2}) => {
                        let x = c / val1.trim_matches(['[', ']', '/']).parse::<u32>().unwrap();
                        let y: u32 = { let (from, to) = val2.trim_matches(['[', ']']).split_once("->").unwrap(); x.to_string().replace(from, to).parse().unwrap() };
                        (x, y)
                    },
                    (Token::Divide{value: val1}, Token::Octal{..}) => {
                        let x = c / val1.trim_matches(['[', ']', '/']).parse::<u32>().unwrap();
                        let y: u32 = format!("{:o}", x).parse().unwrap();
                        (x, y)
                    },
                    (Token::Divide{value: val1}, Token::Backspace) => {
                        let x = c / val1.trim_matches(['[', ']', '/']).parse::<u32>().unwrap();
                        let y = x / 10;
                        (x, y)
                    },

                    (Token::Replace{value: val1}, Token::Number{value: val2}) => {
                        let x: u32 = { let (from, to) = val1.trim_matches(['[', ']']).split_once("->").unwrap(); c.to_string().replace(from, to).parse().unwrap() };
                        let y: u32 = if x == 0 { val2.trim_matches(['[', ']']).parse().unwrap() } else { format!("{}{}", x, val2.trim_matches(['[', ']'])).parse().unwrap() };
                        (x, y)
                    },
                    (Token::Replace{value: val1}, Token::Multiply{value: val2}) => {
                        let x: u32 = { let (from, to) = val1.trim_matches(['[', ']']).split_once("->").unwrap(); c.to_string().replace(from, to).parse().unwrap() };
                        let y = x * val2.trim_matches(['[', ']', '*']).parse::<u32>().unwrap();
                        (x, y)
                    },
                    (Token::Replace{value: val1}, Token::Divide{value: val2}) => {
                        let x: u32 = { let (from, to) = val1.trim_matches(['[', ']']).split_once("->").unwrap(); c.to_string().replace(from, to).parse().unwrap() };
                        let y = x / val2.trim_matches(['[', ']', '/']).parse::<u32>().unwrap();
                        (x, y)
                    },
                    (Token::Replace{value: val1}, Token::Replace{value: val2}) => {
                        let x: u32 = { let (from, to) = val1.trim_matches(['[', ']']).split_once("->").unwrap(); c.to_string().replace(from, to).parse().unwrap() };
                        let y: u32 = { let (from, to) = val2.trim_matches(['[', ']']).split_once("->").unwrap(); x.to_string().replace(from, to).parse().unwrap() };
                        (x, y)
                    },
                    (Token::Replace{value: val1}, Token::Octal{..}) => {
                        let x: u32 = { let (from, to) = val1.trim_matches(['[', ']']).split_once("->").unwrap(); c.to_string().replace(from, to).parse().unwrap() };
                        let y: u32 = format!("{:o}", x).parse().unwrap();
                        (x, y)
                    },
                    (Token::Replace{value: val1}, Token::Backspace) => {
                        let x: u32 = { let (from, to) = val1.trim_matches(['[', ']']).split_once("->").unwrap(); c.to_string().replace(from, to).parse().unwrap() };
                        let y = x / 10;
                        (x, y)
                    },

                    (Token::Octal{..}, Token::Number{value: val2}) => {
                        let x: u32 = format!("{:o}", c).parse().unwrap();
                        let y: u32 = if x == 0 { val2.trim_matches(['[', ']']).parse().unwrap() } else { format!("{}{}", x, val2.trim_matches(['[', ']'])).parse().unwrap() };
                        (x, y)
                    },
                    (Token::Octal{..}, Token::Multiply{value: val2}) => {
                        let x: u32 = format!("{:o}", c).parse().unwrap();
                        let y = x * val2.trim_matches(['[', ']', '*']).parse::<u32>().unwrap();
                        (x, y)
                    },
                    (Token::Octal{..}, Token::Divide{value: val2}) => {
                        let x: u32 = format!("{:o}", c).parse().unwrap();
                        let y = x / val2.trim_matches(['[', ']', '/']).parse::<u32>().unwrap();
                        (x, y)
                    },
                    (Token::Octal{..}, Token::Replace{value: val2}) => {
                        let x: u32 = format!("{:o}", c).parse().unwrap();
                        let y: u32 = { let (from, to) = val2.trim_matches(['[', ']']).split_once("->").unwrap(); x.to_string().replace(from, to).parse().unwrap() };
                        (x, y)
                    },
                    (Token::Octal{..}, Token::Octal{..}) => {
                        let x: u32 = format!("{:o}", c).parse().unwrap();
                        let y: u32 = format!("{:o}", x).parse().unwrap();
                        (x, y)
                    },
                    (Token::Octal{..}, Token::Backspace) => {
                        let x: u32 = format!("{:o}", c).parse().unwrap();
                        let y = x / 10;
                        (x, y)
                    },

                    (Token::Backspace, Token::Number{value: val2}) => {
                        let x = c / 10;
                        let y: u32 = if x == 0 { val2.trim_matches(['[', ']']).parse().unwrap() } else { format!("{}{}", x, val2.trim_matches(['[', ']'])).parse().unwrap() };
                        (x, y)
                    },
                    (Token::Backspace, Token::Multiply{value: val2}) => {
                        let x = c / 10;
                        let y = x * val2.trim_matches(['[', ']', '*']).parse::<u32>().unwrap();
                        (x, y)
                    },
                    (Token::Backspace, Token::Divide{value: val2}) => {
                        let x = c / 10;
                        let y = x / val2.trim_matches(['[', ']', '/']).parse::<u32>().unwrap();
                        (x, y)
                    },
                    (Token::Backspace, Token::Replace{value: val2}) => {
                        let x = c / 10;
                        let y: u32 = { let (from, to) = val2.trim_matches(['[', ']']).split_once("->").unwrap(); x.to_string().replace(from, to).parse().unwrap() };
                        (x, y)
                    },
                    (Token::Backspace, Token::Octal{..}) => {
                        let x = c / 10;
                        let y: u32 = format!("{:o}", x).parse().unwrap();
                        (x, y)
                    },
                    (Token::Backspace, Token::Backspace) => {
                        let x = c / 10;
                        let y = x / 10;
                        (x, y)
                    },

                };
                reached.insert(c); // 1 press
                reached.insert(x); // 2 presses
                reached.insert(j); // 3 presses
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
