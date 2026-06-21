use pewter::compile::compile;
use std::io::{self, Read};

fn main() {
    let mut source = String::new();
    io::stdin().read_to_string(&mut source).unwrap();
    match compile(&source) {
        Ok(ir) => println!("{}", ir),
        Err(e) => eprintln!("Compile error: {}", e),
    }
}
