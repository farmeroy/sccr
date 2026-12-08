mod assembler;
mod lexer;
mod parser;
use std::{
    fs::File,
    io::prelude::*,
    process::{exit, Command},
};

#[derive(Debug)]
enum CompilerError {
    LexError(lexer::LexError),
    ParserError(parser::ParserError),
    AssemblerError(assembler::AssemblerError),
    IoError(std::io::Error),
}

impl From<std::io::Error> for CompilerError {
    fn from(value: std::io::Error) -> Self {
        CompilerError::IoError(value)
    }
}
impl From<lexer::LexError> for CompilerError {
    fn from(value: lexer::LexError) -> Self {
        CompilerError::LexError(value)
    }
}
impl From<parser::ParserError> for CompilerError {
    fn from(value: parser::ParserError) -> Self {
        CompilerError::ParserError(value)
    }
}
impl From<assembler::AssemblerError> for CompilerError {
    fn from(value: assembler::AssemblerError) -> Self {
        CompilerError::AssemblerError(value)
    }
}

fn main() -> Result<(), CompilerError> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        println!("Missing args");
        exit(1);
    }
    let path = args.last().expect("Needs a path arg");
    File::create("to_process.i").unwrap();
    Command::new("gcc")
        .args(["-E", "-P", &path, "-o", "to_process.i"])
        .status()?;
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
    let assembly_ast = assembler::emit_assembly_to_file(root?)?;
    let (out_name, _) = path.split_once('.').unwrap();
    let mut out = File::create_new(format!("{}.s", out_name))?;
    out.write(&assembly_ast.into_bytes())
        .expect("Could not write to out path");

    Command::new("gcc")
        .args([
            format!("{}.s", out_name),
            "-o".to_owned(),
            out_name.to_owned(),
        ])
        .status()?;
    std::fs::remove_file(format!("{}.s", out_name))?;

    Ok(())
}
