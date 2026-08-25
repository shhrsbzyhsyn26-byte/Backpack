mod TokenCreate;
use TokenCreate::Token;
fn main() {
    let vector: Vec<u8> = vec![0, 0, 0, 0, 1, 0, 0, 0, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0];
    let tokenize = TokenCreate::vectok(vector.clone());
    println!("vector input {:?} {:?}", vector, tokenize);
    let mut stack: Vec<u8>,
    let mut heap: Vev<u8>,
    let mut IP: u32 = u32::default();
    while i < &Token.len() {
        if matches!(Token[i] = Token::nop) {
            i += 1;
            IP += 1;
            continue;
        }
        if let Token[i] = Token::push && Token[i+1] = Token::Data(s) {
            let mut data_string_to_vec_bits: Vec<char> = s.clone().chars().collect();
            let data_string_to_vector_bits: Vec<u8> = data_string_to_vec_bits.iter().map(|b| match b { '0' => 0, '1' => 1, _ => '!'}).collect();
            for d in data_string_to_vector_bits {
                stack.push(d);
                i += 1;
                IP += 1;
            }
        }

        }
    }