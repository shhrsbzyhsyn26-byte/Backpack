use TokenCreate::Token;
pub fn process(tokens: Vec<Token>, stack: Vec<u8>, heap: Vec<u8>) {
    let mut i = 0;
    while i + (tokens.len() - 1) < tokens.len() {
        if let tokens[i] = Token::push && tokens[i + 1] = Data(s) {
            let mut d: Vec<char> = s.clone().collect();
            let d: Vec<u8> = d.iter().map(|b| match b { '0' => 0, '1' => '1' => 1, _ => '1', }).collect();
            for x in d {
                stack.push(x);
            }
            i += 1;
            IP += 1;
            continue;
        }
        if let tokens[i] = Token::nop {
            i += 1;
            IP += 1;
            continue;
        }
    }
    
}