use std::iter::Peekable;
use crate::lexer::{self, Token::{self, Constant}};

#[derive(Debug)]
pub enum ASTCreationError {
    FuckAST
}

type Tokens = Peekable<std::vec::IntoIter<Token>>;

#[derive(Debug, Clone)]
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
    let mut lhs = prefix(tokens)?;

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

fn expect_right_brace(
    tokens: &mut Tokens,
) -> Result<(), ASTCreationError> {
    match tokens.next() {
        Some(Token::RightBrace) => Ok(()),
        _ => Err(ASTCreationError::FuckAST),
    }
}

fn prefix(tokens: &mut Tokens) -> Result<AST, ASTCreationError> {
    match tokens.next() {
        Some(Token::Constant(n)) => Ok(AST::Constant(n)),
        Some(Token::Variable) => Ok(AST::Variable),

        Some(Token::LeftBrace) => {
            let inner = expr(tokens, 0)?;

            expect_right_brace(tokens)?;

            Ok(inner)
        }

        Some(op @ Token::Subtraction) => {
            Ok(AST::Unary {
                op,
                rhs: Box::new(expr(tokens, 5)?),
            })
        }

        Some(op @ (
            Token::Sine
            | Token::Cosine
            | Token::Tangent
            | Token::Arcsine
            | Token::Arccosine
            | Token::Arctangent
            | Token::Logarithm
        )) => {
            if !matches!(tokens.next(), Some(Token::LeftBrace)) {
                return Err(ASTCreationError::FuckAST);
            }

            let rhs = expr(tokens, 0)?;

            expect_right_brace(tokens)?;

            Ok(AST::Unary {
                op,
                rhs: Box::new(rhs),
            })
        }

        _ => Err(ASTCreationError::FuckAST),
    } 
}

pub fn parse_ast(tokens: Vec<Token>) -> Result<AST, ASTCreationError> {
    let mut tokens = tokens.into_iter().peekable();

    let result = expr(&mut tokens, 0)?;

    if tokens.peek().is_some() {
        return Err(ASTCreationError::FuckAST);
    }

    Ok(result)
}
