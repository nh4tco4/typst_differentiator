use std::num::ParseFloatError;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum LexerParseError {
    #[error("invalid number {literal:?}: {source}")]
    InvalidNumber {
        literal: String,
        #[source]
        source: ParseFloatError,
    },
    #[error("unknown identifier {0:?}")]
    UnknownIdentifier(String),
    #[error("unexpected character {0:?}")]
    UnexpectedCharacter(char),
}

#[derive(Debug, Clone, Copy)]
pub enum Token {
    Addition,
    Subtraction,
    Exponentiation,
    Multiplication,
    Division,
    Constant(f32),
    Logarithm,
    Sine,
    Cosine,
    Tangent,
    Arctangent,
    Arccosine,
    Arcsine,
    Variable,
    LeftBrace,
    RightBrace,
}

pub fn parse(input: &str) -> Result<Vec<Token>, LexerParseError> {
    let mut tokens: Vec<Token> = Vec::new();
    let mut chars = input.chars().peekable();

    while let Some(c) = chars.next() {
        let token = match c {
            '(' => Token::LeftBrace,
            ')' => Token::RightBrace,
            '+' => Token::Addition,
            '-' => Token::Subtraction,
            '*' => Token::Multiplication,
            '/' => Token::Division,
            '^' => Token::Exponentiation,

            c if c.is_whitespace() => continue,

            '0'..'9' | '.' => {
                let mut number = String::from(c);
                while let Some(next) = chars.next_if(|c| c.is_ascii_digit() || *c == '.') {
                    number.push(next);
                }

                Token::Constant(number.parse::<f32>().map_err(|source| {
                    LexerParseError::InvalidNumber {
                        literal: number,
                        source,
                    }
                })?)
            }

            c if c.is_ascii_alphabetic() => {
                let mut word = String::from(c);

                while let Some(next) = chars.next_if(char::is_ascii_alphabetic) {
                    word.push(next);
                }

                match_word(word)?
            }

            _ => return Err(LexerParseError::UnexpectedCharacter(c)),
        };

        tokens.push(token);
    }

    Ok(tokens)
}

fn match_word(word: String) -> Result<Token, LexerParseError> {
    Ok(match word.as_str() {
        "sin" => Token::Sine,
        "cos" => Token::Cosine,
        "tg" => Token::Tangent,
        "arctg" => Token::Arctangent,
        "arccos" => Token::Arccosine,
        "arcsin" => Token::Arcsine,
        "ln" => Token::Logarithm,
        _ if word.len() == 1 => Token::Variable,
        _ => return Err(LexerParseError::UnknownIdentifier(word)),
    })
}
