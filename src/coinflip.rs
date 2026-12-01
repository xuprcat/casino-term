use rand::prelude::*;
use std::io;
fn main() {

    let mut money:i32 = 30;

    let mut guess;
    let mut headsbool:bool;
    let mut pass:bool;
    let mut betsize = String::new();
    while money > 0 {
    pass = false;
    while !pass {
    betsize = String::new();
    println!("How much to bet?");
    io::stdin()
        .read_line(&mut betsize)
        .expect("Failed to read line");
    let betsize = betsize.trim();
    pass = true;
    for letter in betsize.bytes() {
        if !(48<=letter && letter<58) {
            pass = false;
        }
    }
    if betsize.len() == 0 {
        pass = false;
    }
    if !pass {
        println!("Enter a just a number, no £/$ sign.");
    }
    }
    let betsize:i32 = betsize.trim().parse().expect("\nDon't type a gigantic number please");
    guess = String::new();
    println!("(h)eads or (t)ails");
    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");
    let guess = guess.trim();
    let heads = rand::rng().random_range(0..=9);
    headsbool = heads>=4; 
    if headsbool {
        println!("It was heads")
        }
    else {
        println!("It was tails")
    }
    if (headsbool && guess=="h") || (!headsbool && !(guess=="h")){
       money += betsize; 
       println!("+{betsize}")
    }
    else {
        money -= betsize;
       println!("-{betsize}")
    }
     
    println!("money:{money}");
    }
}
