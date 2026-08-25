mod TokenCreate;
fn main() {
    let vector: u8 = vec![0, 0, 0, 0, 1];
    let tokenize = TokenCreate::vectok(&vector);
    println!("{:?}", tokenize);
}