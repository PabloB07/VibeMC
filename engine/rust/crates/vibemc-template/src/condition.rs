//! Evaluador de condiciones para generación condicional de archivos.
//!
//! Gramática (recursivo descendente, sin `eval`, sin rutas arbitrarias):
//! ```text
//! expr    := or
//! or      := and ("||" and)*
//! and     := not ("&&" not)*
//! not     := "!" not | cmp
//! cmp     := value (("==" | "!=") value)?
//! value   := "true" | "false" | number | string | path
//! path    := ident ("." ident)*
//! ```
//! Los `path` se resuelven contra el contexto JSON: booleanos directos y
//! pertenencia a arrays (`libraries.adventure`).

use serde_json::Value;

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Or,
    And,
    Not,
    Eq,
    Ne,
    LParen,
    RParen,
    True,
    False,
    Num(f64),
    Str(String),
    Path(Vec<String>),
}

fn lex(input: &str) -> Result<Vec<Tok>, String> {
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    let mut toks = Vec::new();
    while i < chars.len() {
        let c = chars[i];
        match c {
            ' ' | '\t' | '\n' | '\r' => i += 1,
            '(' => {
                toks.push(Tok::LParen);
                i += 1;
            }
            ')' => {
                toks.push(Tok::RParen);
                i += 1;
            }
            '&' if i + 1 < chars.len() && chars[i + 1] == '&' => {
                toks.push(Tok::And);
                i += 2;
            }
            '|' if i + 1 < chars.len() && chars[i + 1] == '|' => {
                toks.push(Tok::Or);
                i += 2;
            }
            '=' if i + 1 < chars.len() && chars[i + 1] == '=' => {
                toks.push(Tok::Eq);
                i += 2;
            }
            '!' if i + 1 < chars.len() && chars[i + 1] == '=' => {
                toks.push(Tok::Ne);
                i += 2;
            }
            '!' => {
                toks.push(Tok::Not);
                i += 1;
            }
            '"' | '\'' => {
                let quote = c;
                i += 1;
                let mut s = String::new();
                while i < chars.len() && chars[i] != quote {
                    s.push(chars[i]);
                    i += 1;
                }
                if i >= chars.len() {
                    return Err("string sin cerrar en la condición".to_owned());
                }
                i += 1;
                toks.push(Tok::Str(s));
            }
            c if c.is_ascii_digit() || c == '-' => {
                let mut s = String::new();
                while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                    s.push(chars[i]);
                    i += 1;
                }
                toks.push(Tok::Num(
                    s.parse().map_err(|_| "número inválido".to_owned())?,
                ));
            }
            c if c.is_ascii_alphabetic() || c == '_' => {
                let mut ident = String::new();
                while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                    ident.push(chars[i]);
                    i += 1;
                }
                let mut path = vec![ident];
                while i + 1 < chars.len() && chars[i] == '.' {
                    let save = i;
                    i += 1;
                    if i < chars.len() && (chars[i].is_ascii_alphabetic() || chars[i] == '_') {
                        let mut seg = String::new();
                        while i < chars.len()
                            && (chars[i].is_ascii_alphanumeric() || chars[i] == '_')
                        {
                            seg.push(chars[i]);
                            i += 1;
                        }
                        path.push(seg);
                    } else {
                        i = save;
                        break;
                    }
                }
                match path.len() {
                    1 if path[0] == "true" => toks.push(Tok::True),
                    1 if path[0] == "false" => toks.push(Tok::False),
                    _ => toks.push(Tok::Path(path)),
                }
            }
            other => return Err(format!("carácter inesperado '{other}' en la condición")),
        }
    }
    Ok(toks)
}

fn resolve_path<'a>(ctx: &'a Value, path: &[String]) -> Option<&'a Value> {
    let mut current = ctx;
    for (idx, seg) in path.iter().enumerate() {
        // pertenencia a array: libraries.adventure
        if let Some(arr) = current.as_array() {
            if arr.iter().any(|v| v.as_str() == Some(seg)) {
                // si es el último segmento, el resultado es el booleano de pertenencia
                if idx + 1 == path.len() {
                    return Some(&Value::Bool(true));
                }
                return None;
            }
            return None;
        }
        current = current.get(seg)?;
    }
    Some(current)
}

/// Igualdad tolerante: números por valor (enteros y flotantes coinciden),
/// resto por igualdad estructural.
fn values_equal(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => match (x.as_f64(), y.as_f64()) {
            (Some(x), Some(y)) => (x - y).abs() < f64::EPSILON,
            _ => false,
        },
        _ => a == b,
    }
}

fn truthy(v: Option<&Value>) -> bool {
    match v {
        Some(Value::Bool(b)) => *b,
        Some(Value::Null) | None => false,
        Some(_) => true,
    }
}

struct Parser<'a> {
    toks: &'a [Tok],
    pos: usize,
    ctx: &'a Value,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }
    fn next(&mut self) -> Option<&Tok> {
        let t = self.toks.get(self.pos);
        if t.is_some() {
            self.pos += 1;
        }
        t
    }

    fn parse_or(&mut self) -> Result<bool, String> {
        let mut left = self.parse_and()?;
        while matches!(self.peek(), Some(Tok::Or)) {
            self.next();
            let right = self.parse_and()?;
            left = left || right;
        }
        Ok(left)
    }
    fn parse_and(&mut self) -> Result<bool, String> {
        let mut left = self.parse_not()?;
        while matches!(self.peek(), Some(Tok::And)) {
            self.next();
            let right = self.parse_not()?;
            left = left && right;
        }
        Ok(left)
    }
    fn parse_not(&mut self) -> Result<bool, String> {
        if matches!(self.peek(), Some(Tok::Not)) {
            self.next();
            return Ok(!self.parse_not()?);
        }
        self.parse_cmp()
    }
    fn parse_cmp(&mut self) -> Result<bool, String> {
        let left = self.parse_value()?;
        if matches!(self.peek(), Some(Tok::Eq | Tok::Ne)) {
            let eq = matches!(self.next(), Some(Tok::Eq));
            let right = self.parse_value()?;
            let equal = values_equal(&left, &right);
            return Ok(if eq { equal } else { !equal });
        }
        Ok(truthy(Some(&left)))
    }
    fn parse_value(&mut self) -> Result<Value, String> {
        let ctx = self.ctx;
        match self.next() {
            Some(Tok::True) => Ok(Value::Bool(true)),
            Some(Tok::False) => Ok(Value::Bool(false)),
            Some(Tok::Num(n)) => Ok(Value::from(*n)),
            Some(Tok::Str(s)) => Ok(Value::from(s.clone())),
            Some(Tok::Path(path)) => match resolve_path(ctx, path) {
                Some(v) => Ok(v.clone()),
                None => Ok(Value::Bool(false)), // ruta ausente = falso (fail-closed)
            },
            Some(Tok::LParen) => {
                let inner = self.parse_or()?;
                match self.next() {
                    Some(Tok::RParen) => Ok(Value::Bool(inner)),
                    _ => Err("se esperaba ')'".to_owned()),
                }
            }
            other => Err(format!("se esperaba un valor, encontrado {other:?}")),
        }
    }
}

/// Evalúa una condición contra el contexto. Errores de sintaxis se propagan.
pub fn eval(condition: &str, ctx: &Value) -> Result<bool, String> {
    let toks = lex(condition)?;
    let mut parser = Parser {
        toks: &toks,
        pos: 0,
        ctx,
    };
    let result = parser.parse_or()?;
    if parser.pos != toks.len() {
        return Err(format!("tokens sin consumir en la condición: {condition}"));
    }
    Ok(result)
}
