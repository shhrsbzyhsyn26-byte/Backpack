use crate::TokenCreate::Token;
pub fn process(tokens: Vec<Token>) {
    let mut i = 0;
    let mut IP = 0;
    let mut stack: Vec<Option<i8>> = vec![Some(0)];

    while i < tokens.len() {
        match tokens[i] {
            Token::nop => {
                IP += 1;
                i += 1;
                continue;
            },
            Token::push => {
                match &tokens[i+1] {
                    Token::Data(s) => {
                        let dat = s.clone();
                        let dat0: Vec<char> = dat.chars().collect();
                        let d: Vec<i8> = dat0.iter().map(|b| match b { '0' => 0, '1' => 1, '-1' => -1, _ => '!'}).collect();
                        for x in d {
                            stack.push(Some(x));
                        } println!("Stack: {:?}", stack); i += 2;
                        continue;    
                    }
                    _ => (),
                }
            }
            Token::pop => {
                stack.pop();
                i += 1;
                IP += 1;
                continue;
            },
            Token::plus => {
                let a: i8 = stack[stack.len() - 1].expect("REASON");
                let b: i8 = stack[stack.len() - 2].expect("REASON");
                let result: i8 = a + b;
                let bfor = format!("{:b}", result);
                let vec_number_but_char: Vec<char> = bfor.chars().collect();
                let chartonum: Vec<Option<i8>>= vec_number_but_char.iter().map(|b| match b { '0' => Some(0), '1' => Some(1), '-1' => Some(-1) }).collect();
                for value in chartonum {
                    stack.push(Some(value.expect("REASON")));
                }
                i += 1;
                continue;
            },
            Token::minus => {
                let a: i8 = stack[stack.len() -1].expect("REASON");
                let b: i8 = stack[stack.len() -2].expect("REASON");
                let result: i8 = a - b;
                let bfor = format!("{:b}", result);
                let vnbc: Vec<char> = bfor.chars().collect();
                let vtn: Vec<i8> = vnbc.iter().map(|b| match b { '0' => 0, '1' => 1, _ => -1, }).collect();
                for v in vtn {
                    stack.push(Some(v));
                }
                i += 1;
                continue;
            },
            Token::swap => {
                let len = stack.len();
                stack.swap(len - 1, len - 2);
                i += 1;
                continue;
            },
            Token::copy => {
                let b = stack[stack.len() - 1];
                stack.push(Some(b.expect("REASON")));
                i += 1;
                continue;
            },
            Token::compare => {
                let a: i8 = stack[stack.len() - 1];
                let b: i8 = stack[stack.len() - 2];
                let result: i8 = { if a > b {
                    -1
                }
                if a < b {
                    1
                }
                if a == b {
                    0
                }
            }
            stack.push(Some(result.expect("REASON")));
            i += 1;
            continue;
            }
            _ => (),
        }
    }
    println!("Stack: {:?}", stack);
}