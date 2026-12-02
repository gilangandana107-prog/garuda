//! Nilai runtime Wing + pohon UI.

use crate::ast::Stmt;
use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;
use std::rc::Rc;

/// Lingkungan variabel dengan rantai induk (scope).
pub type EnvRef = Rc<RefCell<Env>>;

#[derive(Debug)]
pub struct Env {
    pub vars: HashMap<String, Value>,
    pub parent: Option<EnvRef>,
}

impl Env {
    /// Lingkungan akar (global).
    pub fn new_root() -> EnvRef {
        Rc::new(RefCell::new(Env { vars: HashMap::new(), parent: None }))
    }

    /// Lingkungan anak yang mewarisi `parent`.
    pub fn child(parent: &EnvRef) -> EnvRef {
        Rc::new(RefCell::new(Env { vars: HashMap::new(), parent: Some(parent.clone()) }))
    }

    pub fn get(&self, name: &str) -> Option<Value> {
        if let Some(v) = self.vars.get(name) {
            return Some(v.clone());
        }
        self.parent.as_ref().and_then(|p| p.borrow().get(name))
    }

    pub fn define(&mut self, name: &str, v: Value) {
        self.vars.insert(name.to_string(), v);
    }

    /// Tetapkan bila sudah ada di rantai; jika tidak, definisikan di scope ini.
    pub fn assign(&mut self, name: &str, v: Value) {
        if self.vars.contains_key(name) {
            self.vars.insert(name.to_string(), v);
            return;
        }
        if let Some(p) = &self.parent {
            if p.borrow().get(name).is_some() {
                p.borrow_mut().assign(name, v);
                return;
            }
        }
        self.vars.insert(name.to_string(), v);
    }
}

#[derive(Debug, Clone)]
pub struct Func {
    pub name: String,
    pub params: Vec<String>,
    pub body: Vec<Stmt>,
    pub env: EnvRef,
}

#[derive(Debug, Clone)]
pub enum Value {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    List(Vec<Value>),
    Func(Rc<Func>),
    Node(Rc<Node>),
    Builtin(String),
}

/// Simpul UI yang dihasilkan `view()` — host yang menerjemahkannya ke widget.
#[derive(Debug, Clone)]
pub struct Node {
    pub kind: String,
    pub label: String,
    pub action: Option<Value>,
    pub children: Vec<Node>,
}

impl Node {
    pub fn new(kind: impl Into<String>) -> Node {
        Node { kind: kind.into(), label: String::new(), action: None, children: Vec::new() }
    }

    pub fn label(mut self, s: impl Into<String>) -> Node {
        self.label = s.into();
        self
    }

    pub fn children(mut self, c: Vec<Node>) -> Node {
        self.children = c;
        self
    }
}

impl PartialEq for Node {
    /// Bandingkan struktur (kind, label, anak). `action` diabaikan karena
    /// berisi closure.
    fn eq(&self, other: &Self) -> bool {
        self.kind == other.kind && self.label == other.label && self.children == other.children
    }
}

impl Value {
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Null => "null",
            Value::Bool(_) => "bool",
            Value::Num(_) => "num",
            Value::Str(_) => "str",
            Value::List(_) => "list",
            Value::Func(_) => "func",
            Value::Node(_) => "UI",
            Value::Builtin(_) => "func",
        }
    }

    /// Kebenaran ala Python: null & salah = false, sisanya true.
    pub fn is_truthy(&self) -> bool {
        match self {
            Value::Null => false,
            Value::Bool(b) => *b,
            _ => true,
        }
    }

    pub fn as_num(&self) -> Option<f64> {
        match self {
            Value::Num(n) => Some(*n),
            _ => None,
        }
    }
}

/// Bentuk angka tanpa `.0` bila bulat.
pub fn fmt_num(n: f64) -> String {
    if n == n.trunc() && n.abs() < 1e15 {
        format!("{}", n as i64)
    } else {
        format!("{n}")
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Null => write!(f, "null"),
            Value::Bool(b) => write!(f, "{b}"),
            Value::Num(n) => write!(f, "{}", fmt_num(*n)),
            Value::Str(s) => write!(f, "{s}"),
            Value::List(items) => {
                write!(f, "[")?;
                for (i, it) in items.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{it}")?;
                }
                write!(f, "]")
            }
            Value::Func(func) => write!(f, "<func {}>", func.name),
            Value::Builtin(name) => write!(f, "<func {name}>"),
            Value::Node(n) => write!(f, "<{}>", n.kind),
        }
    }
}
