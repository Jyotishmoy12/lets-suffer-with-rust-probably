// fn main() {
//     let x:i32 = 42;
//     let y:i32 = 42;
//     let z = 42u32 // u32 is a 32-bit unsigned integer type
// }

fn secret_of_life_u32(x: u32) {
    println!("The secret of life is {}", x)
}

fn secret_of_life_u8(x: u8) {
    println!("The secret of life is {}", x)
}

fn main() {
    let a = 42;
    let b = 42;
    secret_of_life_u32(a);
    secret_of_life_u8(b);
}

// Rust variables are immutable by default unless the mut keyword is used
// for example:

fn main() {
    let a = 42; // Must be changed to let mut a = 42 to permit the assignment below
    a = 43; // Will not compile unless the above is changed
}

// Rust permits the reuse of the variable names (shadowing)

fn main() {
    let a = 42;
    {
        let a = 43; // Shadowing
    }
    a = 43; // Will not compile
    let a = 43; // Shadowing
}
