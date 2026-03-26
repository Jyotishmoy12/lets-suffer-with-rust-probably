fn is_secret_of_life(x: u32) -> bool {
    // Same as if x == 42 {true} else {false}
    x == 42 // Note: ; must be omitted
}
fn main() {
    println!("{}", is_secret_of_life(42));
}
