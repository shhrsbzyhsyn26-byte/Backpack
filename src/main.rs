mod TokenCreate;
use TokenCreate::Token;
mod Process;
use Process::*;
fn main() {
    let vector: Vec<u8> = vec![0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 1, 0, 1, 0];
    let tokenize = TokenCreate::vectok(vector.clone());
    let stack: Vec<Option<u8>> = Vec::new();
    let heap: Vec<Option<u8>> = Vec::new();
    process(tokenize.clone(), stack.clone(), heap.clone());
    println!("{:?}", tokenize.clone());
    println!("Stack[{:?}]", stack);
    println!("Heap[{:?}]", heap);
}