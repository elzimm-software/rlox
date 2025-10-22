mod expr;
mod scanner;
mod token;
mod token_type;
mod parser;
mod error;

use crate::{error::set_error, scanner::Scanner};
use std::{
    env,
    ffi::OsString,
    fs,
    io::{self, Write},
    process::exit,
};
use crate::error::is_error;
use crate::parser::Parser;

// Reads file at <path> and begins execution
fn run_file(path: &OsString) -> io::Result<()> {
    // read file to string
    let raw = fs::read_to_string(path)?;
    // run from string
    run(&raw);
    // exit if execution error not io error
    if is_error() {
        exit(65);
    }
    Ok(())
}

// Begins live REPL execution
fn run_prompt() -> io::Result<()> {
    // open stdin
    let stdin = io::stdin();
    // until interrupt signal
    loop {
        // print prompt
        print!("> ");
        io::stdout().flush()?;

        // read next line
        // returns 0 on interrupt
        let mut buffer = String::new();
        if stdin.read_line(&mut buffer)? == 0 {
            break;
        }

        // run line
        run(&buffer);

        // do not halt execution on error
        set_error(false);
    }

    Ok(())
}

// Execution entrypoint
fn run(source: &str) {
    // scan into tokens
    let mut scanner: Scanner = Scanner::from(source);
    scanner.scan_tokens();
    let tokens = scanner.get_tokens();

    let mut parser = Parser::from(tokens);
    let expression = parser.parse();
    if is_error() {
        return;
    }

    println!("{}", expression.unwrap())
}

fn main() -> io::Result<()> {
    // get args
    let args: Vec<_> = env::args_os().collect();
    let len = args.len();
    if len > 2 { // more than one argument
        println!("Usage: rlox [script]");
        exit(64);
    } else if len == 2 { // exactly one argument
        run_file(&args[1])?;
    } else { // no arguments
        run_prompt()?;
    }
    Ok(())
}
