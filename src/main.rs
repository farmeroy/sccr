use core::fmt;
use std::{
    fs::File,
    io::{prelude::*, Error},
    process::{exit, Command},
    sync::LazyLock,
};

use regex::Regex;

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

mod parser {
    use std::{collections::VecDeque, fmt::Display};

    use super::Token;
    type Identifier = String;

    #[derive(Debug)]
    enum Expression {
        Constant(i64),
    }

    #[derive(Debug)]
    pub enum Statement {
        Return(Expression),
    }

    #[derive(Debug)]
    pub struct Function {
        name: Identifier,
        body: Statement,
    }

    #[derive(Debug)]
    pub struct Program(Function);

    #[derive(Debug)]
    pub enum ParserError {
        UnexpectedToken { expected: String, found: Token },
        UnexpectedEndOfInput,
    }

    type ASTRoot = Program;

    #[derive(Debug)]
    pub struct Parser {
        tokens: VecDeque<Token>,
    }
    impl Parser {
        pub fn new(tokens: Vec<Token>) -> Self {
            Self {
                tokens: VecDeque::from(tokens),
            }
        }
        pub fn parse(&mut self) -> Result<ASTRoot, ParserError> {
            let root = self.parse_program()?;
            Ok(root)
        }
        fn take_token(&mut self) -> Result<Token, ParserError> {
            let token = self
                .tokens
                .pop_front()
                .ok_or(ParserError::UnexpectedEndOfInput)?;
            Ok(token)
        }
        fn expect(&mut self, expected: Token) -> Result<(), ParserError> {
            match self.take_token() {
                Ok(token) => {
                    if token != expected {
                        Err(ParserError::UnexpectedToken {
                            expected: format!("{:?}", expected),
                            found: token,
                        })
                    } else {
                        Ok(())
                    }
                }
                Err(e) => Err(e),
            }
        }
        fn expect_identifier(&mut self) -> Result<String, ParserError> {
            match self.take_token()? {
                Token::Identifier(name) => Ok(name),
                other => Err(ParserError::UnexpectedToken {
                    expected: "Identifier".to_owned(),
                    found: other,
                }),
            }
        }
        fn parse_statement(&mut self) -> Result<Statement, ParserError> {
            self.expect(Token::ReturnKeyword)?;
            let return_val = self.parse_expression()?;
            self.expect(Token::Semicolon)?;
            Ok(Statement::Return(return_val))
        }
        fn parse_expression(&mut self) -> Result<Expression, ParserError> {
            let token = self.take_token()?;
            match token {
                Token::Constant(v) => Ok(Expression::Constant(v)),
                _ => Err(ParserError::UnexpectedToken {
                    expected: "Expression".to_owned(),
                    found: token,
                }),
            }
        }
        fn parse_function(&mut self) -> Result<Function, ParserError> {
            self.expect(Token::IntKeyword)?;
            let name = self.expect_identifier()?;
            self.expect(Token::OpenParenthesis)?;
            self.expect(Token::VoidKeyword)?;
            self.expect(Token::CloseParenthesis)?;
            self.expect(Token::OpenBrace)?;
            let body = self.parse_statement()?;
            self.expect(Token::CloseBrace)?;
            Ok(Function { name, body })
        }
        fn parse_program(&mut self) -> Result<Program, ParserError> {
            let function = self.parse_function()?;
            match self.take_token() {
                Ok(token) => Err(ParserError::UnexpectedToken {
                    expected: "End of file".to_owned(),
                    found: token,
                }),
                _ => Ok(Program(function)),
            }
        }
    }

    pub fn pretty_print(root: &ASTRoot) {
        println!("{:#?}", root);
    }
}

type MakeToken = fn(&str) -> Result<Token, LexError>;

static RULES: LazyLock<Vec<(Regex, MakeToken)>> = LazyLock::new(|| {
    vec![
        (Regex::new(r"^[a-zA-Z_]\w*\b").unwrap(), |s| {
            Ok(Identifier(s.to_owned()))
        }),
        (Regex::new(r"^[0-9]+\b").unwrap(), |s| {
            s.parse()
                .map(Token::Constant)
                .map_err(|_| LexError(s.to_owned()))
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
struct LexError(String);

impl fmt::Display for LexError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Could not lex token from chars: {:?}", self)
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
            .ok_or(LexError(rest.to_string()))?;

        result.push(make_token(&rest[..len])?);
        pos += len;
    }

    Ok(result)
}

fn main() -> Result<(), Error> {
    let mut args: Vec<String> = std::env::args().collect();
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

    let tokens = lex(&contents);
    match &tokens {
        Ok(r) => println!("{:?}", r),
        Err(e) => {
            eprintln!("Lex error: {}", e);
            exit(1);
        }
    }
    if args.contains(&"--lex".to_string()) {
        ()
    }

    let mut parser = parser::Parser::new(tokens.unwrap());
    let root = parser.parse();
    match root {
        Ok(r) => parser::pretty_print(&r),
        Err(e) => {
            eprintln!("Parser Error: {:?}", e);
            exit(1);
        }
    }
    if args.contains(&"--parse".to_string()) {
        ()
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
    #[test]
    fn parser_errors_on_bad_statement() {
        let mut parser = parser::Parser::new(vec![Token::Constant(2), Token::Semicolon]);
        let result = parser.parse();
        assert!(result.is_err())
    }
}
