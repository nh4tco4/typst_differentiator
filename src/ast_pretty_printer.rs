use crate::{lexer::Token, parser::AST};

pub fn ast_to_string(tree: &AST) -> String {
    ast_to_string_prec(tree, 0)
}

fn ast_to_string_prec(tree: &AST, parent_prec: u8) -> String {
    match tree {
        AST::Constant(n) => format!("{n}"),

        AST::Variable => format!("x"),

        AST::Unary { op, rhs } => match op {
            Token::Subtraction => {
                let inner = ast_to_string_prec(rhs, 3); // приоритет унарного минуса выше * и /
                format!("-{inner}")
            }
            _ => {
                let inner = ast_to_string_prec(rhs, 0);
                format!("{}({inner})", op_to_text(op))
            }
        },

        AST::Binary { op, lhs, rhs } => {
            let curr_prec = precedence(op);

            let (left_prec, right_prec) = match op {
                Token::Exponentiation => (curr_prec + 1, curr_prec),
                _ => (curr_prec, curr_prec + 1),
            };

            let text_lhs = ast_to_string_prec(lhs, left_prec);
            let text_rhs = ast_to_string_prec(rhs, right_prec);
            let expr = format!("{text_lhs}{}{text_rhs}", op_to_text(op));

            if curr_prec < parent_prec {
                format!("({expr})")
            } else {
                expr
            }
        }
    }
}

fn precedence(op: &Token) -> u8 {
    match op {
        Token::Addition | Token::Subtraction => 1,
        Token::Multiplication | Token::Division => 2,
        Token::Exponentiation => 4,
        _ => 0,
    }
}

fn op_to_text(op: &Token) -> &'static str {
    match op {
        Token::Addition => "+",
        Token::Subtraction => "-",
        Token::Division => "/",
        Token::Multiplication => "*",
        Token::Exponentiation => "^",
        Token::Sine => "sin",
        Token::Cosine => "cos",
        Token::Tangent => "tg",
        Token::Arcsine => "arcsin",
        Token::Arccosine => "arccos",
        Token::Arctangent => "arctg",
        Token::Logarithm => "ln",
        _ => unreachable!("Unexpected token: {:?}", op),
    }
}
