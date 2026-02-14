use crate::parser::ast::{ASTExpr, AstLHS};
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::{tag, take_while1},
    character::complete::{char, digit1, multispace0, none_of},
    combinator::{all_consuming, map, map_res, recognize},
    multi::{many0, many1, separated_list0, separated_list1},
    sequence::{delimited, pair, separated_pair},
};

// --- Utilities ---

fn ws<'a, F, O, E>(inner: F) -> impl Parser<&'a str, Output = O, Error = E>
where
    F: Parser<&'a str, Output = O, Error = E>,
    E: nom::error::ParseError<&'a str>,
{
    delimited(multispace0, inner, multispace0)
}

// --- Identifier ---

fn is_ident_start(c: char) -> bool {
    c.is_alphabetic() || c == '_'
}

fn is_ident_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn parse_ident(input: &str) -> IResult<&str, String> {
    let check_reserved = |s: String| {
        if s == "let" || s == "in" || s == "defn" {
            Err("reserved keyword")
        } else {
            Ok(s)
        }
    };

    map_res(
        recognize(pair(
            take_while1(is_ident_start),
            many0(take_while1(is_ident_char)),
        )),
        |s: &str| check_reserved(s.to_string()),
    )
    .parse(input)
}

// --- Literals ---

fn parse_int(input: &str) -> IResult<&str, ASTExpr> {
    map_res(digit1, |s: &str| s.parse::<i64>().map(ASTExpr::LitInt)).parse(input)
}

fn parse_str(input: &str) -> IResult<&str, ASTExpr> {
    map(
        delimited(char('"'), recognize(many0(none_of("\""))), char('"')),
        |s: &str| ASTExpr::LitStr(s.to_string()),
    )
    .parse(input)
}

// --- LHS (Patterns) ---

fn parse_lhs_normal(input: &str) -> IResult<&str, AstLHS> {
    map(parse_ident, AstLHS::Normal).parse(input)
}

fn parse_lhs_tuple(input: &str) -> IResult<&str, AstLHS> {
    map(
        delimited(
            char('('),
            ws(separated_list0(ws(char(',')), parse_ident)),
            char(')'),
        ),
        AstLHS::TupleExtract,
    )
    .parse(input)
}

fn parse_lhs(input: &str) -> IResult<&str, AstLHS> {
    alt((parse_lhs_tuple, parse_lhs_normal)).parse(input)
}

// --- Expressions ---

fn parse_paren_expr(input: &str) -> IResult<&str, ASTExpr> {
    map(
        delimited(
            char('('),
            ws(separated_list0(ws(char(',')), parse_expr)),
            char(')'),
        ),
        |exprs| {
            if exprs.len() == 1 {
                exprs[0].clone()
            } else {
                ASTExpr::Tuple(exprs)
            }
        },
    )
    .parse(input)
}

fn parse_atom(input: &str) -> IResult<&str, ASTExpr> {
    alt((
        parse_int,
        parse_str,
        map(parse_ident, ASTExpr::Var),
        parse_paren_expr,
    ))
    .parse(input)
}

fn parse_app(input: &str) -> IResult<&str, ASTExpr> {
    let (input, terms) = many1(ws(parse_atom)).parse(input)?;

    let mut iter = terms.into_iter();
    let first = iter.next().unwrap();

    let res = iter.fold(first, |acc, val| ASTExpr::FuncApp {
        func: Box::new(acc),
        arg: Box::new(val),
    });

    Ok((input, res))
}

fn parse_dollar_chain(input: &str) -> IResult<&str, ASTExpr> {
    let (input, mut exprs) = separated_list1(ws(tag("$")), parse_app).parse(input)?;

    let last = exprs.pop().unwrap();
    let res = exprs
        .into_iter()
        .rev()
        .fold(last, |acc, val| ASTExpr::FuncApp {
            func: Box::new(val),
            arg: Box::new(acc),
        });

    Ok((input, res))
}

fn parse_lambda(input: &str) -> IResult<&str, ASTExpr> {
    let (input, _) = ws(char('\\')).parse(input)?;
    let (input, params) = many1(ws(parse_lhs)).parse(input)?;
    let (input, _) = ws(tag("->")).parse(input)?;
    let (input, body) = parse_expr(input)?;

    let res = params
        .into_iter()
        .rev()
        .fold(body, |acc, param| ASTExpr::Lambda {
            param,
            body: Box::new(acc),
        });

    Ok((input, res))
}

fn parse_let(input: &str) -> IResult<&str, ASTExpr> {
    let (input, _) = ws(tag("let")).parse(input)?;
    let parse_binding = separated_pair(ws(parse_lhs), ws(char('=')), parse_expr);
    let (input, bindings) = separated_list1(ws(char(',')), parse_binding).parse(input)?;
    let (input, _) = ws(tag("in")).parse(input)?;
    let (input, body) = parse_expr(input)?;

    Ok((
        input,
        ASTExpr::Let {
            bindings,
            body: Box::new(body),
        },
    ))
}

pub fn parse_expr(input: &str) -> IResult<&str, ASTExpr> {
    alt((parse_let, parse_lambda, parse_dollar_chain)).parse(input)
}

pub fn parse_full(input: &str) -> IResult<&str, ASTExpr> {
    all_consuming(ws(parse_expr)).parse(input)
}
