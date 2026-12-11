use crate::lexer::{self, Token};
use std::{collections::VecDeque, error::Error, fmt::Display};

type Identifier = String;

#[derive(Debug, PartialEq)]
pub enum Expression {
    Constant(i64),
    Unary(UnaryOperator, Box<Expression>),
}

#[derive(Debug, PartialEq)]
pub enum UnaryOperator {
    Complement,
    Negate,
    Decrement,
}

#[derive(Debug, PartialEq)]
pub enum Statement {
    Return(Expression),
}
#[derive(Debug, PartialEq)]
pub struct Function {
    pub name: Identifier,
    pub body: Statement,
}

#[derive(Debug, PartialEq)]
pub struct Program(pub Function);

#[derive(Debug, PartialEq)]
pub enum ParserError {
    UnexpectedToken { expected: String, found: Token },
    UnexpectedEndOfInput,
}

impl Error for ParserError {}

impl Display for ParserError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParserError::UnexpectedToken { expected, found } => {
                write!(f, "{}, {:?}", expected, found)
            }
            ParserError::UnexpectedEndOfInput => write!(f, "UnexpectedEndOfInput"),
        }
    }
}

pub type ASTRoot = Program;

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
    fn peek(&self) -> Option<&Token> {
        self.tokens.front()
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
        let next_token = self
            .peek()
            .cloned()
            .ok_or(ParserError::UnexpectedEndOfInput)?;
        match next_token {
            Token::Constant(v) => {
                self.take_token()?;
                Ok(Expression::Constant(v.to_owned()))
            }
            Token::Unary(_) => {
                let operator = self.parse_unop()?;
                let inner_exp = self.parse_expression()?;
                Ok(Expression::Unary(operator, Box::new(inner_exp)))
            }
            Token::OpenParenthesis => {
                self.take_token()?;
                let inner_exp = self.parse_expression()?;
                self.expect(Token::CloseParenthesis)?;
                Ok(inner_exp)
            }
            _ => Err(ParserError::UnexpectedToken {
                expected: "Expression".to_owned(),
                found: next_token,
            }),
        }
    }
    fn parse_unop(&mut self) -> Result<UnaryOperator, ParserError> {
        let token = self.take_token()?;
        match token {
            Token::Unary(lexer::UnaryOperator::BitwiseComplimentOperator) => {
                Ok(UnaryOperator::Complement)
            }
            Token::Unary(lexer::UnaryOperator::NegationOperator) => Ok(UnaryOperator::Negate),
            Token::Unary(lexer::UnaryOperator::DecrementOperator) => Ok(UnaryOperator::Decrement),
            found => Err(ParserError::UnexpectedToken {
                expected: "Unary".to_owned(),
                found,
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

#[cfg(test)]
mod tests {

    use std::vec;

    use super::*;

    #[test]
    fn parser_errors_on_bad_statement() {
        let mut parser = Parser::new(vec![Token::Constant(2), Token::Semicolon]);
        let result = parser.parse();
        assert!(result.is_err())
    }
    #[test]
    fn parser_parse_simple_statement() {
        let mut parser = Parser::new(vec![
            Token::ReturnKeyword,
            Token::Constant(2),
            Token::Semicolon,
        ]);
        let result = parser.parse_statement().unwrap();
        assert_eq!(result, Statement::Return(Expression::Constant(2)))
    }
    #[test]
    fn parser_parse_expression_constant() {
        let result = Parser::new(vec![Token::Constant(2)])
            .parse_expression()
            .unwrap();
        assert_eq!(result, Expression::Constant(2))
    }
    #[test]
    fn parses_unary_expression() {
        let result = Parser::new(vec![
            Token::Unary(lexer::UnaryOperator::NegationOperator),
            Token::Constant(2),
        ])
        .parse_expression()
        .unwrap();
        assert_eq!(
            result,
            Expression::Unary(UnaryOperator::Negate, Box::new(Expression::Constant(2)))
        )
    }
    #[test]
    fn parses_expression_inside_parenths() {
        let result = Parser::new(vec![
            Token::OpenParenthesis,
            Token::Unary(lexer::UnaryOperator::NegationOperator),
            Token::OpenParenthesis,
            Token::Constant(2),
            Token::CloseParenthesis,
            Token::CloseParenthesis,
        ])
        .parse_expression()
        .unwrap();
        assert_eq!(
            result,
            Expression::Unary(UnaryOperator::Negate, Box::new(Expression::Constant(2)))
        )
    }
    #[test]
    fn parses_expression_inside_nested_parenths() {
        let result = Parser::new(vec![
            Token::OpenParenthesis,
            Token::OpenParenthesis,
            Token::OpenParenthesis,
            Token::Constant(2),
            Token::CloseParenthesis,
            Token::CloseParenthesis,
            Token::CloseParenthesis,
        ])
        .parse_expression()
        .unwrap();
        assert_eq!(result, Expression::Constant(2))
    }
    #[test]
    fn malformed_expression_errors() {
        let result = Parser::new(vec![
            Token::OpenParenthesis,
            Token::OpenParenthesis,
            Token::OpenParenthesis,
            Token::Constant(2),
            Token::CloseParenthesis,
        ])
        .parse_expression();
        assert!(result.is_err())
    }
}
