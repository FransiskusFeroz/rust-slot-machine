use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

use input_macro::input;
use rand::RngExt;

const LETTERS: [char; 16] = ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'A', 'B', 'C', 'D', 'E', 'F'];
static TOKENS: AtomicU32 = AtomicU32::new(500);
const PAY_IN: u32 = 10;

fn main() {

    loop {
        let tokens: u32 = get_tokens();
        println!("Balance: {tokens} tokens.");
        println!("What would you like to do?");
        println!("commands: tokens, play, quit");

        let command: String = input!();
        match command.to_ascii_lowercase().as_str() {
            "tokens" => manage_tokens(),
            "play" => play_slots(),
            "quit" => return,
            _ => continue,
        }
    }

}

fn set_tokens(val: u32) {
    TOKENS.store(val, Relaxed);
}

fn get_tokens() -> u32 {
    TOKENS.load(Relaxed)
}

fn manage_tokens() {
    loop {
        let tokens: u32 = get_tokens();
        println!("You have {tokens} tokens.");
        println!("What would you like to do?");
        println!("commands: deposit, withdraw, back");

        let command: String = input!();
        match command.to_ascii_lowercase().as_str() {
            "deposit" => {
                let amount_str: String = input!("enter amount...");
                let amount: u32 = amount_str.parse().unwrap_or(0);
                set_tokens(tokens + amount);
            },
            "withdraw" => {
                let amount_str: String = input!("enter amount...");
                let amount: u32 = amount_str.parse().unwrap_or(0);
                set_tokens(tokens - amount);
            },
            "back" => return,
            _ => continue,
        }
    }
}

fn play_slots() {
    let mut board: [[u32; 3]; 3] = [
        [0, 0, 0],
        [0, 0, 0],
        [0, 0, 0]
    ];

    loop {
        let tokens: u32 = get_tokens();
        println!("tokens: {tokens}");
        println!("spin the wheels! one spin costs {PAY_IN} tokens. enter \"back\" to quit.");
        let command: String = input!();
        match command.to_ascii_lowercase().as_str() {
            "back" => return,
            _ => {

                // Check Tokens
                if tokens < PAY_IN {
                    println!("Not enough tokens!");
                    continue;
                }

                // Generate board
                for row in 0..3 {
                    for col in 0..3 {
                        let cell: &mut u32 = &mut board[row][col];
                        *cell = rand::rng().random_range(0x0..=0xf);
                        let val: char = LETTERS[*cell as usize];
                        print!("|{val}");
                    }
                    print!("|\n");
                }

                // Check and pay out accordingly
                let matches: u32 = check_board(&board);
                let payout = matches * 1000;
                set_tokens(tokens + payout - PAY_IN);
                println!("{matches} Matches! Payout: {payout}")
            }
        }
    }

}

fn check_board(board: &[[u32; 3]; 3]) -> u32 {
    let mut matches: u32 = 0;

    // Check orthogonally
    for n in 0..3 {
        // Check Vertically
        if board[0][n] == board[1][n] && board[1][n] == board[2][n] {
            matches += 1;
        };

        // Check Horizontally
        if board[n][0] == board[n][1] && board[n][1] == board [n][2] {
            matches += 1;
        }
    }

    // Checl Diagonally
    if board[0][0] == board[1][1] && board[1][1] == board[2][2] {
        matches += 1
    }
    if board[0][2] == board[1][1] && board[1][1] == board[2][0] {
        matches += 1
    }

    return matches;
}
