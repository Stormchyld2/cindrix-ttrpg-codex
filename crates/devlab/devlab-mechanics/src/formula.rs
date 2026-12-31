//! Small, safe formula language for rules. Nothing from a vault is ever run as code.
//!
//! Numbers, dotted names (`actor.shoot`), `+ - * /`, comparisons, `and` `or` `not`, parentheses,
//! `floor` `ceil` `min` `max`, and dice such as `1d100`, `2d6` and `4d6kh3`.

use std::collections::BTreeSet;
use std::fmt;

use serde::{Deserialize, Deserializer, de::Error as _};
use serde_json::Value;

use crate::dice::{Dice, Keep};

/// Limits keep a hostile or broken vault from exhausting the stack.
const MAX_TOKENS: usize = 400;
const MAX_DEPTH: usize = 60;

#[derive(Debug, Clone, PartialEq)]
pub enum Val {
    Num(f64),
    Bool(bool),
    Text(String),
}

impl Val {
    pub fn num(&self) -> Result<f64, String> {
        match self {
            Val::Num(n) => Ok(*n),
            Val::Bool(b) => Ok(f64::from(u8::from(*b))),
            Val::Text(t) => Err(format!("'{t}' is not a number")),
        }
    }

    pub fn truthy(&self) -> bool {
        match self {
            Val::Num(n) => *n != 0.0,
            Val::Bool(b) => *b,
            Val::Text(t) => !t.is_empty(),
        }
    }

    pub fn json(&self) -> Value {
        match self {
            Val::Num(n) => devlab_contracts::number(*n),
            Val::Bool(b) => Value::Bool(*b),
            Val::Text(t) => Value::String(t.clone()),
        }
    }

    pub fn from_json(v: &Value) -> Option<Val> {
        match v {
            Value::Number(n) => n.as_f64().map(Val::Num),
            Value::Bool(b) => Some(Val::Bool(*b)),
            Value::String(s) => Some(Val::Text(s.clone())),
            _ => None,
        }
    }
}

/// Where a formula finds its named values.
pub trait Lookup {
    fn get(&self, name: &str) -> Result<Val, String>;
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Op {
    Add,
    Sub,
    Mul,
    Div,
    Lt,
    Le,
    Gt,
    Ge,
    Eq,
    Ne,
    And,
    Or,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Func {
    Floor,
    Ceil,
    Min,
    Max,
}

#[derive(Debug, Clone, PartialEq)]
enum Node {
    Val(Val),
    Name(String),
    Dice(u32, u32, Keep),
    Neg(Box<Node>),
    Not(Box<Node>),
    Bin(Op, Box<Node>, Box<Node>),
    Call(Func, Vec<Node>),
}

/// A parsed formula. Syntax errors surface when the vault loads, never halfway through an action.
#[derive(Debug, Clone, PartialEq)]
pub struct Formula {
    text: String,
    node: Node,
}

impl fmt::Display for Formula {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

impl<'de> Deserialize<'de> for Formula {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let text = match Value::deserialize(d)? {
            Value::String(s) => s,
            v @ (Value::Number(_) | Value::Bool(_)) => v.to_string(),
            v => return Err(D::Error::custom(format!("expected a formula, found {v}"))),
        };
        Formula::parse(&text).map_err(D::Error::custom)
    }
}

impl Formula {
    pub fn parse(text: &str) -> Result<Self, String> {
        let tokens = tokenize(text)?;
        if tokens.len() > MAX_TOKENS {
            return Err(format!("formula is too long ({} parts)", tokens.len()));
        }
        let mut p = Parser {
            text,
            tokens,
            at: 0,
            depth: 0,
        };
        let node = p.level(0)?;
        match p.peek() {
            Tok::End => Ok(Self {
                text: text.trim().into(),
                node,
            }),
            t => Err(format!("unexpected {t} in '{text}'")),
        }
    }

    /// Pass `None` for dice where rolling would be wrong, such as in a condition.
    pub fn eval(&self, env: &dyn Lookup, mut dice: Option<&mut Dice>) -> Result<Val, String> {
        eval(&self.node, env, &mut dice).map_err(|e| format!("{e} (in '{}')", self.text))
    }

    pub fn names(&self) -> BTreeSet<&str> {
        fn walk<'a>(n: &'a Node, out: &mut BTreeSet<&'a str>) {
            match n {
                Node::Name(s) => {
                    out.insert(s);
                }
                Node::Neg(a) | Node::Not(a) => walk(a, out),
                Node::Bin(_, a, b) => {
                    walk(a, out);
                    walk(b, out);
                }
                Node::Call(_, args) => args.iter().for_each(|a| walk(a, out)),
                Node::Val(_) | Node::Dice(..) => {}
            }
        }
        let mut out = BTreeSet::new();
        walk(&self.node, &mut out);
        out
    }
}

fn eval(node: &Node, env: &dyn Lookup, dice: &mut Option<&mut Dice>) -> Result<Val, String> {
    Ok(match node {
        Node::Val(v) => v.clone(),
        Node::Name(n) => env.get(n)?,
        Node::Dice(count, sides, keep) => {
            let dice = dice.as_deref_mut().ok_or("dice are not allowed here")?;
            Val::Num(f64::from(dice.roll(*count, *sides, *keep)?))
        }
        Node::Neg(a) => Val::Num(-eval(a, env, dice)?.num()?),
        Node::Not(a) => Val::Bool(!eval(a, env, dice)?.truthy()),
        Node::Bin(Op::And, a, b) => {
            Val::Bool(eval(a, env, dice)?.truthy() && eval(b, env, dice)?.truthy())
        }
        Node::Bin(Op::Or, a, b) => {
            Val::Bool(eval(a, env, dice)?.truthy() || eval(b, env, dice)?.truthy())
        }
        Node::Bin(op, a, b) => {
            let (a, b) = (eval(a, env, dice)?, eval(b, env, dice)?);
            if let Op::Eq | Op::Ne = op {
                let same = match (&a, &b) {
                    (Val::Text(a), Val::Text(b)) => a == b,
                    (Val::Text(_), _) | (_, Val::Text(_)) => false,
                    _ => a.num()? == b.num()?,
                };
                return Ok(Val::Bool(same == (*op == Op::Eq)));
            }
            let (a, b) = (a.num()?, b.num()?);
            match op {
                Op::Add => Val::Num(a + b),
                Op::Sub => Val::Num(a - b),
                Op::Mul => Val::Num(a * b),
                Op::Div if b == 0.0 => return Err("division by zero".into()),
                Op::Div => Val::Num(a / b),
                Op::Lt => Val::Bool(a < b),
                Op::Le => Val::Bool(a <= b),
                Op::Gt => Val::Bool(a > b),
                Op::Ge => Val::Bool(a >= b),
                Op::Eq | Op::Ne | Op::And | Op::Or => unreachable!("handled above"),
            }
        }
        Node::Call(func, args) => {
            let mut v = Vec::with_capacity(args.len());
            for a in args {
                v.push(eval(a, env, dice)?.num()?);
            }
            Val::Num(match func {
                Func::Floor => v[0].floor(),
                Func::Ceil => v[0].ceil(),
                Func::Min => v.into_iter().fold(f64::INFINITY, f64::min),
                Func::Max => v.into_iter().fold(f64::NEG_INFINITY, f64::max),
            })
        }
    })
}

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Num(f64),
    Dice(u32, u32, Keep),
    Word(String),
    Sym(&'static str),
    End,
}

impl fmt::Display for Tok {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Tok::Num(n) => write!(f, "'{n}'"),
            Tok::Dice(..) => f.write_str("dice"),
            Tok::Word(w) => write!(f, "'{w}'"),
            Tok::Sym(s) => write!(f, "'{s}'"),
            Tok::End => f.write_str("end of formula"),
        }
    }
}

fn tokenize(text: &str) -> Result<Vec<Tok>, String> {
    const SYMBOLS: [&str; 14] = [
        "<=", ">=", "==", "!=", "<", ">", "-", "+", "*", "/", "(", ")", ",", "=",
    ];
    let (mut out, mut rest) = (vec![], text.trim_start());
    while let Some(c) = rest.chars().next() {
        let bad = || format!("cannot read '{rest}' in '{text}'");
        let len = if c.is_ascii_alphanumeric() || c == '_' {
            let len = rest
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '.'))
                .unwrap_or(rest.len());
            let word = &rest[..len];
            out.push(if let Some(d) = dice_word(word) {
                d
            } else if c.is_ascii_digit() {
                let plain =
                    word.bytes().all(|b| b.is_ascii_digit() || b == b'.') && !word.ends_with('.');
                Tok::Num(plain.then(|| word.parse().ok()).flatten().ok_or_else(bad)?)
            } else {
                let ok = word
                    .split('.')
                    .all(|p| p.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_'));
                Tok::Word(ok.then(|| word.to_string()).ok_or_else(bad)?)
            });
            len
        } else {
            let sym = SYMBOLS
                .into_iter()
                .find(|s| *s != "=" && rest.starts_with(s))
                .ok_or_else(bad)?;
            out.push(Tok::Sym(sym));
            sym.len()
        };
        rest = rest[len..].trim_start();
    }
    Ok(out)
}

/// Reads `2d6`, `d20`, `4d6kh3`. Anything else is not dice.
fn dice_word(word: &str) -> Option<Tok> {
    let (count, rest) = word.split_once('d')?;
    let digits = |s: &str| {
        s.bytes()
            .all(|b| b.is_ascii_digit())
            .then(|| s.parse::<u32>().ok())
            .flatten()
    };
    let count = if count.is_empty() { 1 } else { digits(count)? };
    let (sides, keep) = if let Some((s, n)) = rest.split_once("kh") {
        (s, Keep::High(digits(n)?))
    } else if let Some((s, n)) = rest.split_once("kl") {
        (s, Keep::Low(digits(n)?))
    } else {
        (rest, Keep::All)
    };
    Some(Tok::Dice(count, digits(sides)?, keep))
}

struct Parser<'a> {
    text: &'a str,
    tokens: Vec<Tok>,
    at: usize,
    depth: usize,
}

/// Binary operators from loosest to tightest. `not` sits between `and` and the comparisons.
const LEVELS: [&[(&str, Op)]; 5] = [
    &[("or", Op::Or)],
    &[("and", Op::And)],
    &[
        ("<=", Op::Le),
        (">=", Op::Ge),
        ("==", Op::Eq),
        ("!=", Op::Ne),
        ("<", Op::Lt),
        (">", Op::Gt),
    ],
    &[("+", Op::Add), ("-", Op::Sub)],
    &[("*", Op::Mul), ("/", Op::Div)],
];
const COMPARE: usize = 2;

impl Parser<'_> {
    fn peek(&self) -> Tok {
        self.tokens.get(self.at).cloned().unwrap_or(Tok::End)
    }

    fn take(&mut self, what: &str) -> bool {
        let hit = match self.peek() {
            Tok::Word(w) => w == what,
            Tok::Sym(s) => s == what,
            _ => false,
        };
        self.at += usize::from(hit);
        hit
    }

    fn need(&mut self, what: &str) -> Result<(), String> {
        if self.take(what) {
            Ok(())
        } else {
            Err(format!("expected '{what}' in '{}'", self.text))
        }
    }

    /// Runs `inner` one level deeper, so nesting is bounded however it is written.
    fn nested(
        &mut self,
        inner: impl FnOnce(&mut Self) -> Result<Node, String>,
    ) -> Result<Node, String> {
        if self.depth >= MAX_DEPTH {
            return Err("formula is nested too deeply".into());
        }
        self.depth += 1;
        let node = inner(self);
        self.depth -= 1;
        node
    }

    fn level(&mut self, n: usize) -> Result<Node, String> {
        let Some(ops) = LEVELS.get(n) else {
            return self.unary();
        };
        if n == COMPARE && self.take("not") {
            return Ok(Node::Not(Box::new(self.nested(|p| p.level(COMPARE))?)));
        }
        let mut node = self.level(n + 1)?;
        while let Some(&(_, op)) = ops.iter().find(|(s, _)| self.take(s)) {
            node = Node::Bin(op, Box::new(node), Box::new(self.level(n + 1)?));
            if n == COMPARE {
                break; // "1 < x < 5" is a mistake, not a range
            }
        }
        Ok(node)
    }

    fn unary(&mut self) -> Result<Node, String> {
        if self.take("-") {
            Ok(Node::Neg(Box::new(self.nested(Self::unary)?)))
        } else {
            self.atom()
        }
    }

    fn atom(&mut self) -> Result<Node, String> {
        let tok = self.peek();
        self.at += 1;
        Ok(match tok {
            Tok::Num(n) => Node::Val(Val::Num(n)),
            Tok::Dice(c, s, k) => Node::Dice(c, s, k),
            Tok::Sym("(") => {
                let node = self.nested(|p| p.level(0))?;
                self.need(")")?;
                node
            }
            Tok::Word(w) if w == "true" || w == "false" => Node::Val(Val::Bool(w == "true")),
            Tok::Word(w) if !matches!(w.as_str(), "and" | "or" | "not") => {
                if !self.take("(") {
                    return Ok(Node::Name(w));
                }
                let func = match w.as_str() {
                    "floor" => Func::Floor,
                    "ceil" => Func::Ceil,
                    "min" => Func::Min,
                    "max" => Func::Max,
                    _ => return Err(format!("unknown function '{w}'")),
                };
                let mut args = vec![self.nested(|p| p.level(0))?];
                while self.take(",") {
                    args.push(self.nested(|p| p.level(0))?);
                }
                self.need(")")?;
                if matches!(func, Func::Floor | Func::Ceil) && args.len() != 1 {
                    return Err(format!("{w} takes one value"));
                }
                Node::Call(func, args)
            }
            t => return Err(format!("unexpected {t} in '{}'", self.text)),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Seven;
    impl Lookup for Seven {
        fn get(&self, name: &str) -> Result<Val, String> {
            match name {
                "a.b" => Ok(Val::Num(7.0)),
                "lit" => Ok(Val::Text("yes".into())),
                _ => Err(format!("unknown value '{name}'")),
            }
        }
    }

    #[test]
    fn arithmetic_and_logic() {
        for (text, want) in [
            ("2 + 3 * 4", 14.0),
            ("(2 + 3) * 4", 20.0),
            ("10 - 3 - 2", 5.0),
            ("-2 + 5", 3.0),
            ("10-3", 7.0),
            ("floor(7 / 2)", 3.0),
            ("max(0, 3 - 5)", 0.0),
            ("1 < 2 and not 3 < 2", 1.0),
            ("a.b * 2", 14.0),
            ("not a.b == 7 or 1 > 2", 0.0),
            ("lit == 3", 0.0),
            ("true", 1.0),
            ("0.5 * 3", 1.5),
        ] {
            let got = Formula::parse(text).unwrap().eval(&Seven, None).unwrap();
            assert_eq!(got.num().unwrap(), want, "{text}");
        }
    }

    #[test]
    fn bad_formulas_are_refused_when_parsed() {
        for text in [
            "",
            "2 +",
            "__import__('os')",
            "2 ** 9",
            "foo(1)",
            "1d6x",
            "1 < 2 < 3",
            "a..b",
            "a.1",
            "(1",
            "x = 2",
            "1.2.3",
            "floor(1, 2)",
            "é",
        ] {
            assert!(Formula::parse(text).is_err(), "{text}");
        }
    }

    #[test]
    fn bad_values_are_refused_when_evaluated() {
        for text in ["1 / 0", "nope", "lit + 1", "1d6"] {
            assert!(
                Formula::parse(text).unwrap().eval(&Seven, None).is_err(),
                "{text}"
            );
        }
        assert!(
            Formula::parse("0d6")
                .unwrap()
                .eval(&Seven, Some(&mut Dice::seeded(1)))
                .is_err()
        );
    }

    #[test]
    fn hostile_nesting_is_an_error_not_a_crash() {
        for text in [
            "(".repeat(390),
            "-".repeat(390) + "1",
            "not ".repeat(390) + "1",
            "min(".repeat(190),
            "1+".repeat(100_000) + "1",
        ] {
            assert!(Formula::parse(&text).is_err());
        }
        assert!(
            Formula::parse(&("1+".repeat(190) + "1"))
                .unwrap()
                .eval(&Seven, None)
                .is_ok()
        );
    }
}
