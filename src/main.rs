mod TokenCreate;
fn main() {
    let vector: Vec<u8> = vec![0, 0, 0, 0, 0];
    let tokenize = TokenCreate::vectok(vector);
    println!("{:?}", tokenize);
}