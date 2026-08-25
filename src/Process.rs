use crate::TokenCreate::Token;
pub fn process(tokens: Vec<Token>) {
    let mut i = 0;
    let mut IP = 0;
    let mut stack: Vec<Option<u8>> = vec![Some(1), Some(0)];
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
                println!("{:?}", stack);
                i += 1;
                IP += 1;
                continue;
            },
            _ => (),
        }
    }
}