pub mod ast;
pub mod env;
pub mod error;
pub mod eval;
pub mod lexer;
pub mod num;
pub mod sexp;
pub mod token;
pub mod value;
pub mod vm;

use crate::eval::eval;
use rustyline::DefaultEditor;

pub fn main() {
    let mut rl = DefaultEditor::new().expect("Failed to create editor");
    println!("ADHD SCM REPL (type :q to quit)");

    loop {
        let line = rl.readline("> ");
        match line {
            Ok(line) => {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                if trimmed == ":q" || trimmed == ":quit" {
                    break;
                }
                rl.add_history_entry(trimmed)
                    .expect("Failed to add history");
                match eval(trimmed) {
                    Ok(values) => {
                        for value in values {
                            println!("{:?}", value);
                        }
                    }
                    Err(err) => {
                        eprintln!("Evaluation error: {}", err);
                    }
                }
            }
            Err(rustyline::error::ReadlineError::Interrupted) => {
                println!("Interrupted (Ctrl-C)");
                continue;
            }
            Err(rustyline::error::ReadlineError::Eof) => {
                println!("EOF (Ctrl-D)");
                break;
            }
            Err(err) => {
                eprintln!("Error reading line: {}", err);
                break;
            }
        }
    }
}
