use std::iter::Peekable;
use crate::lexer::{self, Token::{self, Constant}};

enum ASTCreationError {
    Fuck
}

type Tokens = Peekable<std::vec::IntoIter<Token>>;

#[derive(Debug)]
pub enum AST {
    Constant(f32),
    Variable,

    Unary {
        op: Token,
        rhs: Box<AST>,
    },

    Binary {
        op: Token,
        lhs: Box<AST>,
        rhs: Box<AST>,
    },
}

fn match_power(token: &Token) -> Option<(u8, u8)> {
    match token {
        Token::Addition | Token::Subtraction => Some((1, 2)),
        Token::Multiplication | Token::Division => Some((3, 4)),
        Token::Exponentiation => Some((6, 5)),
        _ => None,
    }
}

fn expr(
    tokens: &mut Tokens,
    min_bp: u8,
) -> Result<AST, ASTCreationError> {
    let mut lhs = match tokens.next() {
        Some(Token::Constant(n)) => AST::Constant(n),
        Some(Token::Variable) => AST::Variable,

        _ => return Err(ASTCreationError::Fuck)
    };

    loop {
        let (left_bp, right_bp) = match tokens
            .peek()
            .and_then(match_power)
        {
            Some(bp) => bp,
            None => break,
        };

        if left_bp < min_bp {
            break;
        }

        let op = tokens.next().unwrap();
        let rhs = expr(tokens, right_bp)?;

        lhs = AST::Binary {
            op,
            lhs: Box::new(lhs),
            rhs: Box::new(rhs),
        };
    }

    Ok(lhs)
}

pub fn parse_ast(tokens: Vec<Token>) -> Result<AST, ASTCreationError> {
    let mut tokens = tokens.into_iter().peekable();

    let result = expr(&mut tokens, 0)?;

    if tokens.peek().is_some() {
        return Err(ASTCreationError::Fuck);
    }

    Ok(result)
}
