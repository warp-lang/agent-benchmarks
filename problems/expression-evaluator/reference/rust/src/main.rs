use std::io::{self, Read};

pub enum Outcome {
    Value(i64),
    Error(usize),
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Number,
    End,
    Power,
    Symbol(u8),
}

/// Scans the input on demand and builds the expression. The input's shape is
/// judged before its arithmetic, so nothing is computed here: `1 2 $` reports
/// the 2, and `10%0 %(*1)` reports the *.
struct Parser<'a> {
    text: &'a [u8],
    position: usize,
    kind: Kind,
    value: i64,
    offset: usize,
}

enum Node {
    Number(i64),
    Neg(Box<Node>),
    Binary {
        operator: u8,
        power: bool,
        offset: usize,
        left: Box<Node>,
        right: Box<Node>,
    },
}

impl<'a> Parser<'a> {
    fn new(text: &'a [u8]) -> Result<Parser<'a>, usize> {
        let mut parser = Parser {
            text,
            position: 0,
            kind: Kind::End,
            value: 0,
            offset: text.len() + 1,
        };
        parser.advance()?;
        Ok(parser)
    }

    /// Reads the next token, skipping whitespace before it.
    fn advance(&mut self) -> Result<(), usize> {
        let text = self.text;
        while self.position < text.len() && matches!(text[self.position], b' ' | b'\t' | b'\r' | b'\n') {
            self.position += 1;
        }
        if self.position == text.len() {
            self.kind = Kind::End;
            self.value = 0;
            self.offset = text.len() + 1;
            return Ok(());
        }
        let character = text[self.position];
        if character.is_ascii_digit() {
            let start = self.position;
            while self.position < text.len() && text[self.position].is_ascii_digit() {
                self.position += 1;
            }
            let digits = std::str::from_utf8(&text[start..self.position]).map_err(|_| start + 1)?;
            self.value = digits.parse().map_err(|_| start + 1)?;
            self.kind = Kind::Number;
            self.offset = start + 1;
            return Ok(());
        }
        if character == b'*' && text[self.position..].starts_with(b"**") {
            self.kind = Kind::Power;
            self.offset = self.position + 1;
            self.position += 2;
            return Ok(());
        }
        if matches!(character, b'(' | b')' | b'+' | b'-' | b'*' | b'/' | b'%') {
            self.kind = Kind::Symbol(character);
            self.offset = self.position + 1;
            self.position += 1;
            return Ok(());
        }
        Err(self.position + 1)
    }

    fn is_symbol(&self, wanted: u8) -> bool {
        self.kind == Kind::Symbol(wanted)
    }

    fn expression(&mut self) -> Result<Node, usize> {
        let mut left = self.term()?;
        while self.is_symbol(b'+') || self.is_symbol(b'-') {
            let (operator, offset) = match self.kind {
                Kind::Symbol(symbol) => (symbol, self.offset),
                _ => unreachable!(),
            };
            self.advance()?;
            let right = self.term()?;
            left = Node::Binary {
                operator,
                power: false,
                offset,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn term(&mut self) -> Result<Node, usize> {
        let mut left = self.unary()?;
        while let Kind::Symbol(operator @ (b'*' | b'/' | b'%')) = self.kind {
            let offset = self.offset;
            self.advance()?;
            let right = self.unary()?;
            left = Node::Binary {
                operator,
                power: false,
                offset,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn unary(&mut self) -> Result<Node, usize> {
        if self.is_symbol(b'-') {
            self.advance()?;
            return Ok(Node::Neg(Box::new(self.unary()?)));
        }
        self.power()
    }

    fn power(&mut self) -> Result<Node, usize> {
        let base = self.primary()?;
        if self.kind != Kind::Power {
            return Ok(base);
        }
        let offset = self.offset;
        self.advance()?;
        let exponent = self.unary()?;
        Ok(Node::Binary {
            operator: b'*',
            power: true,
            offset,
            left: Box::new(base),
            right: Box::new(exponent),
        })
    }

    fn primary(&mut self) -> Result<Node, usize> {
        match self.kind {
            Kind::Number => {
                let value = self.value;
                self.advance()?;
                Ok(Node::Number(value))
            }
            Kind::Symbol(b'(') => {
                self.advance()?;
                let inner = self.expression()?;
                if !self.is_symbol(b')') {
                    return Err(self.offset);
                }
                self.advance()?;
                Ok(inner)
            }
            _ => Err(self.offset),
        }
    }
}

/// Raises `base` to a non-negative exponent by repeated squaring, so a large
/// exponent costs no more time than a small one.
fn power_of(base: i64, mut exponent: u64) -> i64 {
    let mut result: i64 = 1;
    let mut square = base;
    while exponent > 0 {
        if exponent & 1 == 1 {
            result *= square;
        }
        square *= square;
        exponent >>= 1;
    }
    result
}

/// The node's value, left operand before right operand.
fn evaluate_node(node: &Node) -> Result<i64, usize> {
    match node {
        Node::Number(value) => Ok(*value),
        Node::Neg(operand) => Ok(-evaluate_node(operand)?),
        Node::Binary { operator, power, offset, left, right } => {
            let left = evaluate_node(left)?;
            let right = evaluate_node(right)?;
            if *power {
                if right < 0 {
                    return Err(*offset);
                }
                return Ok(power_of(left, right as u64));
            }
            if matches!(*operator, b'/' | b'%') {
                if right == 0 {
                    return Err(*offset);
                }
                let quotient = left / right;
                return Ok(if *operator == b'/' { quotient } else { left - quotient * right });
            }
            Ok(match *operator {
                b'+' => left + right,
                b'-' => left - right,
                _ => left * right,
            })
        }
    }
}

/// Returns the value, or the 1-based offset where the expression has none.
pub fn evaluate(expression: &str) -> Outcome {
    let mut parser = match Parser::new(expression.as_bytes()) {
        Ok(parser) => parser,
        Err(offset) => return Outcome::Error(offset),
    };
    let root = match parser.expression() {
        Ok(root) => root,
        Err(offset) => return Outcome::Error(offset),
    };
    if parser.kind != Kind::End {
        return Outcome::Error(parser.offset);
    }
    match evaluate_node(&root) {
        Ok(value) => Outcome::Value(value),
        Err(offset) => Outcome::Error(offset),
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).expect("read stdin");
    let text = String::from_utf8_lossy(&input);
    match evaluate(&text) {
        Outcome::Value(value) => println!("{}", value),
        Outcome::Error(offset) => println!("error {}", offset),
    }
}
