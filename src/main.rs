use rand::prelude::*;
use std::io;
fn getbetsize() -> i32 {
    let mut betsize = String::new();
    let mut quit = false;
    println!("How much to bet? q to quit: ");
    io::stdin()
        .read_line(&mut betsize)
        .expect("Failed to read line");
    let betsize = betsize.trim();
    for letter in betsize.bytes() {
        if !(48<=letter && letter<58) {
            quit = true;
        }
    }
    if betsize.len() == 0 {
        quit = true;
    }
    if quit {
        -1
    }
    else {
        let betsize:i32 = betsize.trim().parse().expect("\nError in parsing number");
        betsize
    }
}
fn totalfunc(array:[i32;11],silent:bool) -> i32 {
    let mut total = 0;
    let mut aces = 0;
    for i in array {
        if i<=10{
            if !silent && i != 0{
                if i > 1 {
                    print!("{i} ");
                }
                else if i == 1 {
                    print!("A ");
                    total += 10;
                    aces += 1;
                } 
            }
            total += i;
        }
        else {
            if !silent{
                if i == 11 {
                    print!("J ");
                }
                if i == 12 {
                    print!("Q ");
                }
                if i == 13 {
                    print!("K ");
                }
            }
            total += 10
        }    
    }
    for _i in 0..aces {
        if total > 21 {
            total -= 10;
        }
    }
    total
}
fn totalwithoutput(array:[i32;11]) -> i32 {
    totalfunc(array,false)
}
fn blackjack(mut money:i32) -> i32 {
    let mut result:i32;
    let mut betsize = 0;
    while money > 0 && betsize >= 0 {
        betsize = getbetsize();
        if betsize >= 0 {
            println!("Blackjack: total 0");
            const MAXCARDS :usize= 11;
            let mut player: [i32; MAXCARDS] = [0,0,0,0,0,0,0,0,0,0,0]; 
            let mut stopped = false;
            let mut i = 0;
            let mut cardvalue;
            let mut total = 0;
            while i<MAXCARDS && !stopped && total < 21 {
                cardvalue = rand::rng().random_range(1..=13);
                player[i] = cardvalue;
                println!("Want another card(y/n)");
                let mut response = String::new();
                io::stdin()
                    .read_line(&mut response)
                    .expect("error in reading line");
                if response == "y\n"{
                    total = totalwithoutput(player);
                    println!("total: {total}");
                }
                else {
                    stopped = true;
                }
                i += 1; 
            }
            println!("Bot scores:");
            let mut bot : [i32; MAXCARDS] = [0,0,0,0,0,0,0,0,0,0,0];
            i = 0;
            while totalfunc(bot,true)<17{
                bot[i] = rand::rng().random_range(1..=13);
                i+=1;
            }
            let bottotal = totalwithoutput(bot);
            println!("total: {bottotal}");
            if total > 21 {
                if bottotal > 21 {
                    result = 0;
                }
                else {
                    result = -1;
                }
            }
            else if bottotal > 21 {
                result = 1;
            }
            else if total > bottotal {
                result = 1;
            }
            else if total < bottotal {
                result = -1;
            }
            else {
                result = 0;
            }
            if result == 1 {
                println!("You win");
                money += betsize;
            }
            if result == 0 {
                println!("It's a draw");
            }
            if result == -1 {
                println!("You lose");
                money -= betsize;
            }
            println!("money:{money}");
        }
    }
    money
}
fn coinflip(mut money:i32) -> i32 {
    let mut guess;
    let mut headsbool:bool;
    let mut betsize = 0;
    while money > 0 && betsize >= 0 {
        betsize = getbetsize();
        if betsize >= 0 {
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
    println!("Not a valid input, quitting...");
    money
}

fn main() {
    let mut money:i32 = 100;
    let mut game:String;
    while money > 0 {
        println!("money:{money}");
        game = String::new();
        println!("(b)lackjack, (c)oin flip,  ");
        io::stdin()
            .read_line(&mut game)
            .expect("Unable to read line");
        if game == "c\n"{
            money = coinflip(money);
        }
        else if game == "b\n" {
            money = blackjack(money);
        }
        else {
            println!("Not a valid game");
        }
    }

}
