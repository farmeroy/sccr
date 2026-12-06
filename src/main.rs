use core::fmt;
use std::{
    env::{self, Args},
    ffi::os_str::Display,
    fmt::write,
    fs::File,
    io::{prelude::*, Error},
    process::{exit, Command},
    sync::LazyLock,
};

use regex::{Error as RegexError, Regex};

use crate::Token::Identifier;

#[derive(Debug, PartialEq)]
enum Token {
    Identifier(String),
    Constant(i64),
    IntKeyword,
    OpenParenthesis,
    CloseParenthesis,
    VoidKeyword,
    OpenBrace,
    CloseBrace,
    ReturnKeyword,
    Semicolon,
}

type MakeToken = fn(&str) -> Result<Token, LexError>;

static RULES: LazyLock<Vec<(Regex, MakeToken)>> = LazyLock::new(|| {
    vec![
        (Regex::new(r"^[a-zA-Z_]\w*\b").unwrap(), |s| {
            Ok(Identifier(s.to_owned()))
        }),
        (Regex::new(r"^[0-9]+\b").unwrap(), |s| {
            s.parse().map(Token::Constant).map_err(|_| LexError)
        }),
        (Regex::new(r"^int\b").unwrap(), |_| Ok(Token::IntKeyword)),
        (Regex::new(r"^void\b").unwrap(), |_| Ok(Token::VoidKeyword)),
        (Regex::new(r"^return\b").unwrap(), |_| {
            Ok(Token::ReturnKeyword)
        }),
        (Regex::new(r"^\(").unwrap(), |_| Ok(Token::OpenParenthesis)),
        (Regex::new(r"^\)").unwrap(), |_| Ok(Token::CloseParenthesis)),
        (Regex::new(r"^\{").unwrap(), |_| Ok(Token::OpenBrace)),
        (Regex::new(r"^\}").unwrap(), |_| Ok(Token::CloseBrace)),
        (Regex::new(r"^\;").unwrap(), |_| Ok(Token::Semicolon)),
    ]
});

#[derive(Debug, Clone)]
struct LexError;

impl fmt::Display for LexError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Could not lex token")
    }
}

fn lex(input: &str) -> Result<Vec<Token>, LexError> {
    let mut result = vec![];

    let mut pos = 0;

    while pos < input.len() {
        let rest = &input[pos..];
        let trimmed = rest.trim_start();
        if rest.len() != trimmed.len() {
            pos += rest.len() - trimmed.len();
            continue;
        }

        let (len, make_token) = RULES
            .iter()
            .filter_map(|(re, tk)| re.find(rest).map(|m| (m.end(), tk)))
            .max_by_key(|(len, _)| *len)
            .ok_or(LexError)?;

        result.push(make_token(&rest[..len])?);
        pos += len;
    }

    Ok(result)
}

fn main() -> Result<(), Error> {
    let args = env::args();
    // just handle lexing right now
    if args.len() < 2 {
        println!("Missing args");
        exit(1);
    }
    let path = args.last().unwrap();
    File::create("to_process.i").unwrap();
    Command::new("gcc")
        .args(["-E", "-P", &path, "-o", "to_process.i"])
        .status()?;
    let mut file = File::open("to_process.i").expect("Could not open file");
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;

    let res = lex(&contents);
    match res {
        Ok(r) => println!("{:?}", r),
        Err(e) => {
            eprintln!("Lex error: {}", e);
            exit(1);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::vec;

    use super::*;

    #[test]
    fn lexes_single_identifier() {
        let tokens = lex("foo").unwrap();
        assert_eq!(tokens, vec![Token::Identifier("foo".to_string())]);
    }
    #[test]
    fn lexes_single_constant() {
        let tokens = lex("123").unwrap();
        assert_eq!(tokens, vec![Token::Constant(123)])
    }
    #[test]
    fn lexes_two_identifiers() {
        let tokens = lex("foo bar").unwrap();
        assert_eq!(
            tokens,
            vec![
                Token::Identifier("foo".to_string()),
                Token::Identifier("bar".to_string())
            ]
        );
    }
    #[test]
    fn lexes_int_keyword() {
        let tokens = lex("int").unwrap();
        assert_eq!(tokens, vec![Token::IntKeyword])
    }
    #[test]
    fn lexes_void_keyword() {
        assert_eq!(lex("void").unwrap(), vec![Token::VoidKeyword])
    }
    #[test]
    fn lexes_return_keyword() {
        assert_eq!(lex("return").unwrap(), vec![Token::ReturnKeyword])
    }
    #[test]
    fn lexes_open_parenthesis() {
        let tokens = lex("(").unwrap();
        assert_eq!(tokens, vec![Token::OpenParenthesis])
    }
    #[test]
    fn lexes_close_parenthesis() {
        assert_eq!(lex(")").unwrap(), vec![Token::CloseParenthesis])
    }
    #[test]
    fn lexes_open_brace() {
        assert_eq!(lex("{").unwrap(), vec![Token::OpenBrace])
    }
    #[test]
    fn lexes_close_brace() {
        assert_eq!(lex("}").unwrap(), vec![Token::CloseBrace])
    }
    #[test]
    fn errors_on_invalid_token() {
        assert!(lex("123abc").is_err());
    }
}
