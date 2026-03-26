// fn main() {
//     let mut x = 40;
//     while x != 42 {
//         x += 1;
//     }
// }

fn main() {
    // Will not print 43; use 40..=43 to inlude 43
    for x in 40..43 {
        println!("{}", x);
    }
}
