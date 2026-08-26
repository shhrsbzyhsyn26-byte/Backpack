mod TokenCreate;
use TokenCreate::Token;
mod Process;
use Process::*;
fn main() {
    let vector: Vec<u8> = vec![0, 0, 1, 1, 1];
    let tokenize = TokenCreate::vectok(vector.clone());
    process(tokenize.clone());
    println!("{:?}", tokenize);
}