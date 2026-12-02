//! Lexer Wing: sumber -> daftar token.

use crate::WingError;

#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    Num(f64),
    Str(String),
    Word(String),
    Punct(String),
    Eof,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub tok: Tok,
    pub line: usize,
}

const PUNCT: &str = "+-*/%()[]{},;.:<>!=";

pub fn lex(src: &str) -> Result<Vec<Token>, WingError> {
    let chars: Vec<char> = src.chars().collect();
    let mut i = 0;
    let mut line = 1;
    let mut out = Vec::new();

    while i < chars.len() {
        let c = chars[i];
        if c == '\n' {
            line += 1;
            i += 1;
            continue;
        }
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c.is_ascii_digit() {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                i += 1;
            }
            let s: String = chars[start..i].iter().collect();
            let n = s
                .parse::<f64>()
                .map_err(|_| WingError::new(format!("angka tidak valid: {s}"), line))?;
            out.push(Token { tok: Tok::Num(n), line });
            continue;
        }
        if c == '"' {
            let start_line = line;
            i += 1;
            let mut s = String::new();
            loop {
                if i >= chars.len() {
                    return Err(WingError::new("string tidak ditutup", start_line));
                }
                let ch = chars[i];
                if ch == '"' {
                    i += 1;
                    break;
                }
                if ch == '\\' && i + 1 < chars.len() {
                    i += 1;
                    s.push(match chars[i] {
                        'n' => '\n',
                        't' => '\t',
                        'r' => '\r',
                        other => other,
                    });
                    i += 1;
                    continue;
                }
                if ch == '\n' {
                    line += 1;
                }
                s.push(ch);
                i += 1;
            }
            out.push(Token { tok: Tok::Str(s), line: start_line });
            continue;
        }
        if c.is_alphabetic() || c == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let s: String = chars[start..i].iter().collect();
            out.push(Token { tok: Tok::Word(s), line });
            continue;
        }

        let two: String = chars[i..(i + 2).min(chars.len())].iter().collect();
        if matches!(two.as_str(), "==" | "!=" | "<=" | ">=" | "&&" | "||") {
            out.push(Token { tok: Tok::Punct(two), line });
            i += 2;
            continue;
        }
        if PUNCT.contains(c) {
            out.push(Token { tok: Tok::Punct(c.to_string()), line });
            i += 1;
            continue;
        }
        return Err(WingError::new(format!("karakter tak dikenal: {c}"), line));
    }

    out.push(Token { tok: Tok::Eof, line });
    Ok(out)
}
