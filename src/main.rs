mod assembler;
mod lexer;
mod parser;
mod tacky;
use std::{
    error::Error,
    fs::File,
    io::prelude::*,
    path::Path,
    process::{exit, Command},
};

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        println!("Missing args");
        exit(1);
    }
    let path = args.last().expect("Needs a path arg");
    let path = Path::new(path);
    let to_process_path = path.with_extension("i");
    File::create(&to_process_path)?;
    Command::new("gcc")
        .args(["-E", "-P"])
        .arg(&path)
        .arg("-o")
        .arg(&to_process_path)
        .status()?;
    let mut pre_processed_file = File::open(&to_process_path).expect("Could not open file");
    let mut contents = String::new();
    pre_processed_file.read_to_string(&mut contents)?;

    std::fs::remove_file(to_process_path)?;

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

    let mut parser = parser::Parser::new(tokens.clone().unwrap());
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

    let mut tacky = tacky::TackyGenerator::new();
    let tacky_program = tacky.emit(root?);

    if args.contains(&"--tacky".to_string()) {
        println!("{:#?}", tacky_program);
        return Ok(());
    }

    let assembly_ast = assembler::emit_assembly_to_file(tacky_program);

    if args.contains(&"--codegen".to_string()) {
        println!("{:#?}", assembly_ast);
        return Ok(());
    }
    let ams_path = path.with_extension("s");
    let exe_path = path.with_extension("");
    let mut out = match File::create(&ams_path) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("Error creating file {:?}", ams_path);
            eprintln!("{:?}", e);
            exit(1)
        }
    };
    out.write(&assembly_ast.unwrap().into_bytes())
        .expect("Could not write to out path");

    Command::new("gcc")
        .arg(&ams_path)
        .arg("-o")
        .arg(exe_path)
        .status()?;
    match std::fs::remove_file(&ams_path) {
        Ok(_) => Ok(()),
        Err(e) => {
            eprintln!("Error removing file: {:?}", ams_path);
            eprintln!("{:?}", e);
            exit(1)
        }
    }
    // Ok(())
}
