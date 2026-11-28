use crate::{lexer::Token, parser::AST};
use Token::*;

fn constant(n: f32) -> AST {
    AST::Constant(n)
}

fn binary(op: Token, lhs: AST, rhs: AST) -> AST {
    AST::Binary {
        op,
        lhs: Box::new(lhs),
        rhs: Box::new(rhs),
    }
}

fn unary(op: Token, rhs: AST) -> AST {
    AST::Unary {
        op,
        rhs: Box::new(rhs),
    }
}

fn add(u: AST, v: AST) -> AST {
    binary(Addition, u, v)
}

fn sub(u: AST, v: AST) -> AST {
    binary(Subtraction, u, v)
}

fn mul(u: AST, v: AST) -> AST {
    binary(Multiplication, u, v)
}

fn div(u: AST, v: AST) -> AST {
    binary(Division, u, v)
}

fn pow(u: AST, v: AST) -> AST {
    binary(Exponentiation, u, v)
}

fn neg(u: AST) -> AST {
    unary(Subtraction, u)
}

fn square(u: AST) -> AST {
    pow(u, constant(2.0))
}

fn sqrt(u: AST) -> AST {
    pow(u, constant(0.5))
}

pub fn differentiate_ast(tree: &AST) -> AST {
    match tree {
        AST::Constant(_) => constant(0.0),
        AST::Variable => constant(1.0),

        AST::Binary { op, lhs, rhs } => {
            let u = lhs.as_ref();
            let v = rhs.as_ref();

            let du = differentiate_ast(u);
            let dv = differentiate_ast(v);

            match op {
                // (u + v)' = u' + v'
                Addition => add(du, dv),

                // (u - v)' = u' - v'
                Subtraction => sub(du, dv),

                // (uv)' = u'v + uv'
                Multiplication => add(
                    mul(du, v.clone()),
                    mul(u.clone(), dv),
                ),

                // (u/v)' = (u'v - uv') / v^2
                Division => div(
                    sub(
                        mul(du, v.clone()),
                        mul(u.clone(), dv),
                    ),
                    square(v.clone()),
                ),

                Exponentiation => match v {
                    // (u^0)' = 0
                    AST::Constant(n) if *n == 0.0 => {
                        constant(0.0)
                    }

                    // (u^1)' = u'
                    AST::Constant(n) if *n == 1.0 => du,

                    // (u^n)' = n * u^(n-1) * u'
                    AST::Constant(n) => mul(
                        mul(
                            constant(*n),
                            pow(u.clone(), constant(*n - 1.0)),
                        ),
                        du,
                    ),

                    // (a^v)' = a^v * ln(a) * v'
                    _ if matches!(u, AST::Constant(_)) => mul(
                        mul(
                            tree.clone(),
                            unary(Logarithm, u.clone()),
                        ),
                        dv,
                    ),

                    // (u^v)' = u^v * (v'ln(u) + vu'/u)
                    _ => mul(
                        tree.clone(),
                        add(
                            mul(
                                dv,
                                unary(Logarithm, u.clone()),
                            ),
                            mul(
                                v.clone(),
                                div(du, u.clone()),
                            ),
                        ),
                    ),
                },

                _ => unreachable!("Invalid binary operator: {:?}", op),
            }
        }

        AST::Unary { op, rhs } => {
            let u = rhs.as_ref();
            let du = differentiate_ast(u);

            match op {
                // (sin(u))' = cos(u) * u'
                Sine => mul(
                    unary(Cosine, u.clone()),
                    du,
                ),

                // (cos(u))' = -sin(u) * u'
                Cosine => mul(
                    neg(unary(Sine, u.clone())),
                    du,
                ),

                // (tg(u))' = u' / cos^2(u)
                Tangent => div(
                    du,
                    square(unary(Cosine, u.clone())),
                ),

                // (arcsin(u))' = u' / sqrt(1 - u^2)
                Arcsine => div(
                    du,
                    sqrt(sub(
                        constant(1.0),
                        square(u.clone()),
                    )),
                ),

                // (arccos(u))' = -u' / sqrt(1 - u^2)
                Arccosine => neg(div(
                    du,
                    sqrt(sub(
                        constant(1.0),
                        square(u.clone()),
                    )),
                )),

                // (arctg(u))' = u' / (1 + u^2)
                Arctangent => div(
                    du,
                    add(
                        constant(1.0),
                        square(u.clone()),
                    ),
                ),

                // (ln(u))' = u' / u
                Logarithm => div(du, u.clone()),

                // (-u)' = -u'
                Subtraction => neg(du),

                // (+u)' = u'
                Addition => du,

                _ => unreachable!("Invalid unary operator: {:?}", op),
            }
        }
    }
}
