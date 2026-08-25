mod TokenCreate;
fn main() {
    let vector: Vec<u8> = vec![0, 0, 0, 0, 1, 0, 0, 1, 0, 1, 1, 1, 1, 1];
    let tokenize = TokenCreate::vectok(vector);
    println!("{:?}", tokenize);
}