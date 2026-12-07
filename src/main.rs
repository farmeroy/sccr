mod assembler;
mod lexer;
mod parser;
use std::{
    fs::File,
    io::{prelude::*, Error},
    path::Path,
    process::{exit, Command},
};

fn main() -> Result<(), Error> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        println!("Missing args");
        exit(1);
    }
    let path = args.last().unwrap();
    File::create("to_process.i").unwrap();
    Command::new("gcc")
        .args(["-E", "-P", &path, "-o", "to_process.i"])
        .status()?;
    let path = Path::new(path);
    let file_name = path.file_name();
    let mut file = File::open("to_process.i").expect("Could not open file");
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;

    let tokens = lexer::lex(&contents);
    match &tokens {
        Ok(r) => println!("{:?}", r),
        Err(e) => {
            eprintln!("Lex error: {}", e);
            exit(1);
        }
    }
    if args.contains(&"--lex".to_string()) {
        return Ok(());
    }

    let mut parser = parser::Parser::new(tokens.unwrap());
    let root = parser.parse();
    match &root {
        Ok(r) => parser::pretty_print(&r),
        Err(e) => {
            eprintln!("Parser Error: {:?}", e);
            exit(1);
        }
    }
    if args.contains(&"--parse".to_string()) {
        return Ok(());
    }
    let assembly_ast = assembler::gen_program(root.unwrap());
    println!("{:#?}", assembly_ast);
    Ok(())
}
