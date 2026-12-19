use regex::Regex;

use core::fmt;
use std::sync::LazyLock;

#[derive(Debug, PartialEq, Clone)]
pub enum Token {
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
    Unary(UnaryOperator),
    Binary(BinaryOperator),
}

#[derive(Debug, PartialEq, Clone)]
pub enum UnaryOperator {
    BitwiseComplimentOperator,
    NegationOperator,
    DecrementOperator,
}
#[derive(Debug, PartialEq, Clone)]
pub enum BinaryOperator {
    Addition,
    Multiplication,
    Division,
    Remainder,
}

type MakeToken = fn(&str) -> Result<Token, LexError>;

static RULES: LazyLock<Vec<(Regex, MakeToken)>> = LazyLock::new(|| {
    vec![
        (Regex::new(r"^[a-zA-Z_]\w*\b").unwrap(), |s| {
            Ok(Token::Identifier(s.to_owned()))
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
        (Regex::new(r"^~").unwrap(), |_| {
            Ok(Token::Unary(UnaryOperator::BitwiseComplimentOperator))
        }),
        (Regex::new(r"^-").unwrap(), |_| {
            Ok(Token::Unary(UnaryOperator::NegationOperator))
        }),
        (Regex::new(r"^--").unwrap(), |_| {
            Ok(Token::Unary(UnaryOperator::DecrementOperator))
        }),
        (Regex::new(r"^\+").unwrap(), |_| {
            Ok(Token::Binary(BinaryOperator::Addition))
        }),
        (Regex::new(r"^\*").unwrap(), |_| {
            Ok(Token::Binary(BinaryOperator::Multiplication))
        }),
        (Regex::new(r"^/").unwrap(), |_| {
            Ok(Token::Binary(BinaryOperator::Division))
        }),
        (Regex::new(r"^%").unwrap(), |_| {
            Ok(Token::Binary(BinaryOperator::Remainder))
        }),
    ]
});

#[derive(Debug, Clone)]
pub struct LexError(String);

impl fmt::Display for LexError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Could not lex token from chars: {:?}", self.0)
    }
}

pub fn lex(input: &str) -> Result<Vec<Token>, LexError> {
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
    fn lexes_a_bitwise_compliment_operator() {
        let result = lex("~").unwrap();
        assert_eq!(
            result,
            vec![Token::Unary(UnaryOperator::BitwiseComplimentOperator)]
        );
        assert!(result.contains(&Token::Unary(UnaryOperator::BitwiseComplimentOperator)));
        let result = lex("~5").unwrap();
        assert!(result.contains(&Token::Unary(UnaryOperator::BitwiseComplimentOperator)));
        let result = lex("~~").unwrap();
        assert_eq!(
            result,
            vec![
                Token::Unary(UnaryOperator::BitwiseComplimentOperator),
                Token::Unary(UnaryOperator::BitwiseComplimentOperator)
            ]
        )
    }
    #[test]
    fn lexes_a_negation_operator() {
        let result = lex("-5").unwrap();
        assert!(result.contains(&Token::Unary(UnaryOperator::NegationOperator)));
        let result = lex("--5").unwrap();
        assert!(!result.contains(&Token::Unary(UnaryOperator::NegationOperator)));
    }
    #[test]
    fn lexes_a_decrement_operator() {
        let result = lex("--").unwrap();
        assert_eq!(result, vec![Token::Unary(UnaryOperator::DecrementOperator)]);
    }
    #[test]
    fn lexes_adjacent_decrement_operators() {
        let result = lex("----").unwrap();
        assert_eq!(
            result,
            vec![
                Token::Unary(UnaryOperator::DecrementOperator),
                Token::Unary(UnaryOperator::DecrementOperator)
            ]
        );
    }
    #[test]
    fn lexes_separated_decrement_operators() {
        let result = lex("--5--").unwrap();
        let split_operators = vec![
            Token::Unary(UnaryOperator::DecrementOperator),
            Token::Constant(5),
            Token::Unary(UnaryOperator::DecrementOperator),
        ];
        assert_eq!(result, split_operators);
    }
    #[test]
    fn lexes_a_decrement_with_negation_operator() {
        let result = lex("---").unwrap();
        assert_eq!(
            result,
            vec![
                Token::Unary(UnaryOperator::DecrementOperator),
                Token::Unary(UnaryOperator::NegationOperator),
            ]
        )
    }
    #[test]
    fn lexes_binary_op_addition() {
        assert_eq!(
            lex("+").unwrap(),
            vec![Token::Binary(BinaryOperator::Addition)]
        )
    }
    #[test]
    fn lexes_binary_op_multiplication() {
        assert_eq!(
            lex("*").unwrap(),
            vec![Token::Binary(BinaryOperator::Multiplication)]
        )
    }
    #[test]
    fn lexes_binary_op_division() {
        assert_eq!(
            lex("/").unwrap(),
            vec![Token::Binary(BinaryOperator::Division)]
        )
    }
    #[test]
    fn lexes_binary_op_remainder() {
        assert_eq!(
            lex("%").unwrap(),
            vec![Token::Binary(BinaryOperator::Remainder)]
        )
    }
}
