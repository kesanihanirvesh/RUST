/*
Shadowing means declaring a new variable with the same name as an existing variable using let.
*/

fn main() {
    let x = 5;

    let x = x + 1;

    println!("The value of x is: {}", x);
}