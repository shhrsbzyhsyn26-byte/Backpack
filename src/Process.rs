use crate::TokenCreate::Token;
pub fn process(tokens: Vec<Token>) {
    let mut i = 0;
    let mut IP = 0;
    let mut stack: Vec<Option<u8>> = vec![Some(0)];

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
                        let d: Vec<u8> = dat0.iter().map(|b| match b { '0' => 0, _ => 1}).collect();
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
                let a: u8 = stack[stack.len() - 1].expect("REASON");
                let b: u8 = stack[stack.len() - 2].expect("REASON");
                let result: u8 = a + b;
                let bfor = format!("{:b}", result);
                let vec_number_but_char: Vec<char> = bfor.chars().collect();
                let chartonum: Vec<Option<u8>>= vec_number_but_char.iter().map(|b| match b { '0' => Some(0), _ => Some(1) }).collect();
                for value in chartonum {
                    stack.push(Some(value.expect("REASON")));
                }
                i += 1;
                continue;
            },
            Token::minus => {
                let a: u8 = stack[stack.len() -1].expect("REASON");
                let b: u8 = stack[stack.len() -2].expect("REASON");
                let result: u8 = a - b;
                let bfor = format!("{:b}", result);
                let vnbc: Vec<char> = bfor.chars().collect();
                let vtn: Vec<u8> = vnbc.iter().map(|b| match b { '0' => 0, _ => 0, }).collect();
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
            _ => (),
        }
    }
    println!("Stack: {:?}", stack);
}