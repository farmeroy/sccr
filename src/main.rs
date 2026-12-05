use regex::Regex;

#[derive(Debug, PartialEq)]
enum TokenKind {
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

fn lex(input: &str) -> Vec<TokenKind> {
    let identifier_re = Regex::new(r"^[a-zA-Z_]\w*\b").unwrap();
    let constant_re = Regex::new(r"^[0-9]+\b").unwrap();
    let int_re = Regex::new(r"^int\b");
    let mut result = vec![];

    let mut pos = 0;

    while pos < input.len() {
        if let Some(m) = identifier_re.find(&input[pos..]) {
            result.push(TokenKind::Identifier(input[pos..m.end()].to_string()));
            pos = m.end();
        }

        pos += 1;
    }

    result
}

fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lexes_single_identifier() {
        let tokens = lex("foo");
        assert_eq!(tokens, vec![TokenKind::Identifier("foo".to_string())]);
    }
}
