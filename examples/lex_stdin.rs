use logos::Logos;
use pewter::lex::Token;
use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();

    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let lexer = Token::lexer(&line);

        print!("Line: {line:?} -> tokens: [");

        let mut first = true;
        for result in lexer {
            if !first {
                print!(", ");
            }
            first = false;

            match result {
                Ok(token) => print!("{token:?}"),
                Err(_) => print!("<error>"),
            }
        }

        println!("]");
    }
}
