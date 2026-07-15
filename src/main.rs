// so yeah, my thoughts here. so to make this i'm guessing i'll need to create a mutable variable to handle input
// n print some stuff
// from rust docs i gotta import smth for inputs n stuff
use std::io;

fn main() {
    // gotta tell user what to do if the program name isn't self explanatory enough
    println!("wsg, this a guessing game");
    println!("input your numberrrr :3");
    // made variable
    let mut number = String::new();
    // shit i dont understand (i get it like 25%) that i yoinked from rust docs
    io::stdin()
        .read_line(&mut number)
        .expect("Failed to read line or smth");
    // printing user's guess
    println!("you guessed: {number}");
}
