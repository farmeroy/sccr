use crate::lexer::Token;
use std::{collections::VecDeque, error::Error, fmt::Display};

// Recursive descent parser
// recursive descent parsers use a a different function
// to parse each symbol.
//
type Identifier = String;

/// An expression gets parsed either a 'factor'
/// or pair of expressions joined by a BinaryOperator
/// <factor> | <exp> <binop> <exp>
/// the concept of factor and exp exist in the parser
/// rather than in the AST
#[derive(Debug, PartialEq)]
pub enum Expression {
    Constant(i64),
    Unary(UnaryOperator, Box<Expression>),
    Binary {
        op: BinaryOperator,
        left: Box<Expression>,
        right: Box<Expression>,
    },
}

impl Expression {
    fn binary(op: BinaryOperator, left: Expression, right: Expression) -> Self {
        Expression::Binary {
            op,
            left: Box::new(left),
            right: Box::new(right),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum UnaryOperator {
    Complement,
    Negate,
    Decrement,
}

impl TryFrom<Token> for UnaryOperator {
    type Error = ParserError;
    fn try_from(token: Token) -> Result<Self, Self::Error> {
        match token {
            Token::Tilde => Ok(UnaryOperator::Complement),
            Token::Hyphen => Ok(UnaryOperator::Negate),
            Token::DoubleHyphen => Ok(UnaryOperator::Decrement),
            found => Err(ParserError::UnexpectedToken {
                expected: "Unary".to_owned(),
                found,
            }),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum BinaryOperator {
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
    BitwiseAND,
    BitwiseOR,
    BitwiseXOR,
    BitwiseLeftShift,
    BitwiseRightShift,
}

impl BinaryOperator {
    fn precedence(&self) -> i32 {
        match self {
            BinaryOperator::BitwiseOR => 37,
            BinaryOperator::BitwiseXOR => 38,
            BinaryOperator::BitwiseAND => 39,
            BinaryOperator::BitwiseLeftShift => 40,
            BinaryOperator::BitwiseRightShift => 40,
            BinaryOperator::Add => 45,
            BinaryOperator::Subtract => 45,
            BinaryOperator::Divide => 50,
            BinaryOperator::Multiply => 50,
            BinaryOperator::Remainder => 50,
        }
    }
}

impl TryFrom<&Token> for BinaryOperator {
    type Error = ParserError;
    fn try_from(value: &Token) -> Result<Self, Self::Error> {
        match value {
            Token::Plus => Ok(BinaryOperator::Add),
            Token::Hyphen => Ok(BinaryOperator::Subtract),
            Token::Star => Ok(BinaryOperator::Multiply),
            Token::Slash => Ok(BinaryOperator::Divide),
            Token::Percent => Ok(BinaryOperator::Remainder),
            Token::LeftShift => Ok(BinaryOperator::BitwiseLeftShift),
            Token::RightShift => Ok(BinaryOperator::BitwiseRightShift),
            Token::Ampersand => Ok(BinaryOperator::BitwiseAND),
            Token::Bar => Ok(BinaryOperator::BitwiseOR),
            Token::Caret => Ok(BinaryOperator::BitwiseXOR),
            found => Err(ParserError::InvalidBinaryOp {
                found: found.to_owned(),
            }),
        }
    }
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
    InvalidBinaryOp { found: Token },
    UnexpectedEndOfInput,
}

impl Error for ParserError {}

impl Display for ParserError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParserError::UnexpectedToken { expected, found } => {
                write!(f, "Expected {}, found {:?}", expected, found)
            }
            ParserError::UnexpectedEndOfInput => write!(f, "UnexpectedEndOfInput"),
            ParserError::InvalidBinaryOp { found } => {
                write!(f, "Expected BinaryOperator found {:?}", found)
            }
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
    fn peek(&self) -> Result<&Token, ParserError> {
        self.tokens.front().ok_or(ParserError::UnexpectedEndOfInput)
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
        let return_val = self.parse_exp()?;
        self.expect(Token::Semicolon)?;
        Ok(Statement::Return(return_val))
    }

    /// Factors (simple expressions) can be parsed using recursive descent
    /// `<factor> ::= <int> | <unop> <factor> | "("<exp>")"`
    /// expressions (eg binary operators) require precedence climbing
    fn parse_factor(&mut self) -> Result<Expression, ParserError> {
        let token = self.take_token()?;
        match token {
            Token::Constant(v) => Ok(Expression::Constant(v)),
            Token::Tilde | Token::Hyphen | Token::DoubleHyphen => {
                let operator = UnaryOperator::try_from(token)?;
                let inner_exp = self.parse_factor()?;
                Ok(Expression::Unary(operator, Box::new(inner_exp)))
            }
            Token::OpenParenthesis => {
                let inner_exp = self.parse_exp()?;
                self.expect(Token::CloseParenthesis)?;
                Ok(inner_exp)
            }
            other => Err(ParserError::UnexpectedToken {
                expected: "Expression".to_owned(),
                found: other,
            }),
        }
    }

    /// use precedence climbing to parse binary operators
    /// `<exp> := <factor> | <exp> <binop> <exp>`
    fn parse_exp_with_precedence(
        &mut self,
        min_precedence: i32,
    ) -> Result<Expression, ParserError> {
        let mut left = self.parse_factor()?;
        while let Ok(op) = self.peek().and_then(BinaryOperator::try_from)
            && op.precedence() >= min_precedence
        {
            let op = BinaryOperator::try_from(&self.take_token()?)?;
            let right = self.parse_exp_with_precedence(op.precedence() + 1)?;
            left = Expression::binary(op, left, right);
        }
        Ok(left)
    }
    fn parse_exp(&mut self) -> Result<Expression, ParserError> {
        self.parse_exp_with_precedence(0)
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
            .parse_factor()
            .unwrap();
        assert_eq!(result, Expression::Constant(2))
    }
    #[test]
    fn parses_unary_expression() {
        let result = Parser::new(vec![Token::Hyphen, Token::Constant(2)])
            .parse_factor()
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
            Token::Hyphen,
            Token::OpenParenthesis,
            Token::Constant(2),
            Token::CloseParenthesis,
            Token::CloseParenthesis,
        ])
        .parse_factor()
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
        .parse_factor()
        .unwrap();
        assert_eq!(result, Expression::Constant(2))
    }
    #[test]
    fn parses_expression_only_parenths() {
        let result = Parser::new(vec![
            Token::OpenParenthesis,
            Token::OpenParenthesis,
            Token::CloseParenthesis,
            Token::CloseParenthesis,
        ])
        .parse_factor();
        assert!(result.is_err());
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
        .parse_factor();
        assert!(result.is_err())
    }
    #[test]
    fn parses_binary_op_addition() {
        let result = Parser::new(vec![Token::Constant(1), Token::Plus, Token::Constant(2)])
            .parse_exp()
            .unwrap();
        assert_eq!(
            result,
            Expression::binary(
                BinaryOperator::Add,
                Expression::Constant(1),
                Expression::Constant(2)
            )
        )
    }
    #[test]
    fn parses_binary_op_multiplication() {
        let result = Parser::new(vec![Token::Constant(2), Token::Star, Token::Constant(2)])
            .parse_exp()
            .unwrap();
        assert_eq!(
            result,
            Expression::Binary {
                op: BinaryOperator::Multiply,
                left: Box::new(Expression::Constant(2)),
                right: Box::new(Expression::Constant(2))
            }
        )
    }
    #[test]
    fn binary_op_mutliply_precedes_add() {
        let result = Parser::new(vec![
            Token::Constant(1),
            Token::Plus,
            Token::Constant(2),
            Token::Star,
            Token::Constant(3),
        ])
        .parse_exp()
        .unwrap();
        assert_eq!(
            result,
            Expression::Binary {
                op: BinaryOperator::Add,
                left: Box::new(Expression::Constant(1)),
                right: Box::new(Expression::Binary {
                    op: BinaryOperator::Multiply,
                    left: Box::new(Expression::Constant(2)),
                    right: Box::new(Expression::Constant(3))
                })
            }
        );
    }
    #[test]
    fn binary_op_parenths_overrides_precedence() {
        let result = Parser::new(vec![
            Token::Constant(1),
            Token::Star,
            Token::OpenParenthesis,
            Token::Constant(2),
            Token::Plus,
            Token::Constant(3),
            Token::CloseParenthesis,
        ])
        .parse_exp()
        .unwrap();
        assert_eq!(
            result,
            Expression::Binary {
                op: BinaryOperator::Multiply,
                left: Box::new(Expression::Constant(1)),
                right: Box::new(Expression::Binary {
                    op: BinaryOperator::Add,
                    left: Box::new(Expression::Constant(2)),
                    right: Box::new(Expression::Constant(3))
                })
            }
        )
    }
    #[test]
    fn binary_op_subtract_is_left_associative() {
        let result = Parser::new(vec![
            Token::Constant(1),
            Token::Hyphen,
            Token::Constant(2),
            Token::Hyphen,
            Token::Constant(3),
        ])
        .parse_exp()
        .unwrap();
        assert_eq!(
            result,
            Expression::binary(
                BinaryOperator::Subtract,
                Expression::binary(
                    BinaryOperator::Subtract,
                    Expression::Constant(1),
                    Expression::Constant(2)
                ),
                Expression::Constant(3)
            )
        )
    }
    #[test]
    fn parse_bitwise_and() {
        let result = Parser::new(vec![
            Token::Constant(1),
            Token::Ampersand,
            Token::Constant(2),
        ])
        .parse_exp()
        .unwrap();
        assert_eq!(
            result,
            Expression::Binary {
                op: BinaryOperator::BitwiseAND,
                left: Box::new(Expression::Constant(1)),
                right: Box::new(Expression::Constant(2))
            }
        )
    }
    #[test]
    fn parse_bitwise_or() {
        let result = Parser::new(vec![Token::Constant(1), Token::Bar, Token::Constant(2)])
            .parse_exp()
            .unwrap();
        assert_eq!(
            result,
            Expression::Binary {
                op: BinaryOperator::BitwiseOR,
                left: Box::new(Expression::Constant(1)),
                right: Box::new(Expression::Constant(2))
            }
        )
    }
    #[test]
    fn parse_bitwise_xor() {
        let result = Parser::new(vec![Token::Constant(1), Token::Caret, Token::Constant(2)])
            .parse_exp()
            .unwrap();
        assert_eq!(
            result,
            Expression::Binary {
                op: BinaryOperator::BitwiseXOR,
                left: Box::new(Expression::Constant(1)),
                right: Box::new(Expression::Constant(2))
            }
        )
    }
    #[test]
    fn parse_bitwise_left_shift() {
        let result = Parser::new(vec![
            Token::Constant(1),
            Token::LeftShift,
            Token::Constant(2),
        ])
        .parse_exp()
        .unwrap();
        assert_eq!(
            result,
            Expression::Binary {
                op: BinaryOperator::BitwiseLeftShift,
                left: Box::new(Expression::Constant(1)),
                right: Box::new(Expression::Constant(2))
            }
        )
    }
    #[test]
    fn parse_bitwise_right_shift() {
        let result = Parser::new(vec![
            Token::Constant(1),
            Token::RightShift,
            Token::Constant(2),
        ])
        .parse_exp()
        .unwrap();
        assert_eq!(
            result,
            Expression::Binary {
                op: BinaryOperator::BitwiseRightShift,
                left: Box::new(Expression::Constant(1)),
                right: Box::new(Expression::Constant(2))
            }
        )
    }
    #[test]
    fn parse_bitwise_leftshift_after_add() {
        let result = Parser::new(vec![
            Token::Constant(1),
            Token::LeftShift,
            Token::Constant(2),
            Token::Plus,
            Token::Constant(3),
        ])
        .parse_exp()
        .unwrap();
        assert_eq!(
            result,
            Expression::binary(
                BinaryOperator::BitwiseLeftShift,
                Expression::Constant(1),
                Expression::binary(
                    BinaryOperator::Add,
                    Expression::Constant(2),
                    Expression::Constant(3)
                )
            )
        )
    }
    #[test]
    fn parse_bitwise_right_shift_after_add() {
        let result = Parser::new(vec![
            Token::Constant(1),
            Token::RightShift,
            Token::Constant(2),
            Token::Plus,
            Token::Constant(3),
        ])
        .parse_exp()
        .unwrap();
        assert_eq!(
            result,
            Expression::binary(
                BinaryOperator::BitwiseRightShift,
                Expression::Constant(1),
                Expression::binary(
                    BinaryOperator::Add,
                    Expression::Constant(2),
                    Expression::Constant(3)
                )
            )
        )
    }
    #[test]
    fn parse_bitwise_and_after_left_shift() {
        let result = Parser::new(vec![
            Token::Constant(1),
            Token::Ampersand,
            Token::Constant(2),
            Token::LeftShift,
            Token::Constant(3),
        ])
        .parse_exp()
        .unwrap();
        assert_eq!(
            result,
            Expression::binary(
                BinaryOperator::BitwiseAND,
                Expression::Constant(1),
                Expression::binary(
                    BinaryOperator::BitwiseLeftShift,
                    Expression::Constant(2),
                    Expression::Constant(3)
                )
            )
        )
    }
    #[test]
    fn parse_bitwise_xor_after_bitwise_and() {
        let result = Parser::new(vec![
            Token::Constant(1),
            Token::Caret,
            Token::Constant(2),
            Token::Ampersand,
            Token::Constant(3),
        ])
        .parse_exp()
        .unwrap();
        assert_eq!(
            result,
            Expression::binary(
                BinaryOperator::BitwiseXOR,
                Expression::Constant(1),
                Expression::binary(
                    BinaryOperator::BitwiseAND,
                    Expression::Constant(2),
                    Expression::Constant(3)
                )
            )
        )
    }
    #[test]
    fn parse_bitwise_or_after_bitwise_xor() {
        let result = Parser::new(vec![
            Token::Constant(1),
            Token::Bar,
            Token::Constant(2),
            Token::Caret,
            Token::Constant(3),
        ])
        .parse_exp()
        .unwrap();
        assert_eq!(
            result,
            Expression::binary(
                BinaryOperator::BitwiseOR,
                Expression::Constant(1),
                Expression::binary(
                    BinaryOperator::BitwiseXOR,
                    Expression::Constant(2),
                    Expression::Constant(3)
                )
            )
        )
    }
}
