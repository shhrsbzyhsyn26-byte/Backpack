#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token {
    nop,
    push,
    Data(String),
    pop,
    plus,
    minus,
    swap,
    copy,
    compare,
}
//vectok = vector to token
pub fn vectok(vector: Vec<u8>) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut i = 0;
    while i + (vector.len() - 1) < vector.len() {
        if vector[i] == 0 && vector[i + 1] == 0 && vector[i + 2] == 0 && vector[i+3] == 0 && vector[i+4] == 0 {
            tokens.push(Token::nop);
            i += 5;
            continue;
        }
        if vector[i] == 0 && vector[i+1] == 0 && vector[i+2] == 0 && vector[i+3] == 0 && vector[i+4] == 1 {
            tokens.push(Token::push);
            i += 5;
            let mut start = i;
            i += 4;
            let chars: Vec<char> = vector[start..=i].iter().map(|b| match b { 0 => '0', 1 => '1', _ => '!', }).collect();
        // cts = chars to string
        let cts: String = chars.into_iter().collect();
        let number = u64::from_str_radix(&cts, 2).unwrap();
        start = i;
        for _ in 0..number as usize {
            i += 1;
        }
        let len: Vec<char> = vector[start+1..=i].iter().map(|b| match b { 0 => '0', _ => '1',}).collect();
        let cts0: String = len.into_iter().collect();
        let number0 = u64::from_str_radix(&cts0, 2).unwrap();
        start = i;
        for _ in 0..number0 as usize {
            i += 1;
        }
        let data = vector[start+1..=i].iter().map(|b| match b { 0 => '0', 1 => '1', _ => '1',}).collect();
        tokens.push(Token::Data(data));
        i += 1;
        continue;
        }
        if vector[i] == 0 && vector[i+1] == 0 && vector[i+2] == 0 && vector[i+3] == 1 && vector[i+4] == 0 {
            tokens.push(Token::pop);
            i += 5;
            continue;
        }
        if vector[i] == 0 && vector[i+1] == 0 && vector[i+2] == 0 && vector[i+3] == 1 && vector[i+4] == 1 {
            tokens.push(Token::plus);
            i += 5;
            continue;
        }
        if vector[i] == 0 && vector[i+1] == 0 && vector[i+2] == 1 && vector[i+3] == 0 && vector[i+4] == 0 {
            tokens.push(Token::minus);
            i += 5;
            continue;
        }
        if vector[i] == 0 && vector[i+1] == 0 && vector[i+2] == 1 && vector[i+3] == 0 && vector[i+4] == 1 {
            tokens.push(Token::swap);
            i += 5;
            continue;
        }
        if vector[i] == 0 && vector[i+1] == 0 && vector[i+2] == 1 && vector [i+3] == 1 && vector[i+4] == 1 {
            tokens.push(Token::copy);
            i += 5;
            continue;
        }
        if vector[i] == 0 && vector[i+1] == 1 && vector[i+2] == 0 && vector[i+3] == 0 && vector[i+4] == 0 {
            tokens.push(Token::compare);
            i += 5;
            continue;
        }

    }
    tokens
}