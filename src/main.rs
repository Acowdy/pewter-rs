use logos::Logos;
use pewter::lex::Token;
use std::io;

fn main() {
    for line in io::stdin().lines() {
        let line = line.unwrap();
        let mut lexer = Token::lexer(line.as_str());
        while let Some(result) = lexer.next() {
            match result {
                Ok(token) => {
                    println!("Token {:?} {:?}", token, lexer.span());
                }
                Err(error) => {
                    println!("Error {:?}", error);
                }
            }
        }
    }
}
