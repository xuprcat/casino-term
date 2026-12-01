use std::io;
use rand::prelude::*;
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
fn main() {
    let mut result:i32;
    let mut playerscore = 0;
    let mut botscore = 0;
    loop {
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
        playerscore += 1;
    }
    if result == 0 {
        println!("It's a draw");
    }
    if result == -1 {
        println!("You lose");
        botscore += 1;
    }
    println!("\
Score
You: {playerscore}
Bot: {botscore}
Next game...\
");
    }
}
