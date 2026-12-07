fn main(){
    let x=5 ; //immutable variable cannot be changed
    println!("The value of x is: {}", x);
}

fn main(){
    let mut x=5 ; //mutable variable can be changed
    x=5 ;
    println!("The value of x is: {}", x);
}