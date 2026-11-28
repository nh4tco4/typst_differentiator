#[derive(Debug)]
pub enum LexerParseError {
    Fuck,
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
                while let Some(&next) = chars.peek() {
                    if !next.is_ascii_digit() && next != '.' {
                        break;
                    }

                    number.push(chars.next().unwrap());
                }

                Token::Constant(
                    number.parse::<f32>()
                        .map_err(|_| LexerParseError::Fuck)?
                )
            },

            c if c.is_ascii_alphabetic() => {
                let mut word = String::from(c);

                while let Some(&next) = chars.peek() {
                    if !next.is_ascii_alphabetic() {
                        break;
                    }

                    word.push(chars.next().unwrap());
                }

                match_word(&word).map_err(|_| LexerParseError::Fuck)?
            },

            _ => {
                Err(LexerParseError::Fuck)?
            }
        };

        tokens.push(token);
    }

    Ok(tokens)
}

fn match_word(word: &str) -> Result<Token, LexerParseError> {
    if word.len() == 1 {
        return Ok(Token::Variable);
    };

    if word == "sin" {
        return Ok(Token::Sine);
    } else if word == "cos" {
        return Ok(Token::Cosine);
    } else if word == "tg" {
        return Ok(Token::Tangent);
    } else if word == "arctg" {
        return Ok(Token::Arctangent);
    } else if word == "arccos" {
        return Ok(Token::Arccosine);
    } else if word == "arcsin" {
        return Ok(Token::Arcsine);
    } else if word == "ln" {
        return Ok(Token::Logarithm);
    }

    return Err(LexerParseError::Fuck);
}
