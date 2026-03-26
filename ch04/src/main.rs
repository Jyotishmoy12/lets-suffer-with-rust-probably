// In Rust, if is actually an expression, i.e., it can be used to assign values, but it also behaves like a statement

// fn main() {
//     let x = 5;
//     let y = if x == 5 { 10 } else { 15 };
//     println!("The value of y is: {}", y);
// }

fn main() {
    let x = 42;
    if x < 42 {
        println!("Smaller than the secret of life");
    } else if x == 42 {
        println!("Exactly the secret of life");
    }
    let is_secret_of_life = true;
    if x == 42 {
        true
    } else {
        false
    };
    println!("Is the secret of life true? {}", is_secret_of_life);
}
