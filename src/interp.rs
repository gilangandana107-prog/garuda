//! Evaluator pohon (tree-walk) Wing.
//!
//! Catatan: kesalahan runtime saat ini tidak melacak baris (dilaporkan sebagai
//! `line: 0`). Menambahkan pelacakan baris pada AST = upgrade berikutnya.

use crate::ast::{Expr, Stmt};
use crate::value::{Env, EnvRef, Func, Node, Value};
use crate::{builtins, WingError};
use std::rc::Rc;

/// Sinyal alur-kendali internal, tidak bocor ke pemanggil.
enum Flow {
    Normal,
    Return(Value),
    Break,
    Continue,
}

pub struct Interp {
    pub globals: EnvRef,
    pub out: Vec<String>,
    pub max_steps: u64,
    steps: u64,
}

impl Default for Interp {
    fn default() -> Self {
        Self::new()
    }
}

impl Interp {
    pub fn new() -> Self {
        let globals = Env::new_root();
        builtins::register(&mut globals.borrow_mut());
        Interp { globals, out: Vec::new(), max_steps: 1_000_000, steps: 0 }
    }

    fn tick(&mut self) -> Result<(), WingError> {
        self.steps += 1;
        if self.steps > self.max_steps {
            return Err(WingError::new("batas langkah terlampaui (loop tak berujung?)", 0));
        }
        Ok(())
    }

    pub fn run(&mut self, program: &[Stmt]) -> Result<(), WingError> {
        let env = self.globals.clone();
        match self.exec_block(program, env)? {
            Flow::Normal => Ok(()),
            _ => Err(WingError::new("'return'/'break' di luar fungsi/loop", 0)),
        }
    }

    fn exec_block(&mut self, stmts: &[Stmt], env: EnvRef) -> Result<Flow, WingError> {
        for s in stmts {
            match self.exec(s, env.clone())? {
                Flow::Normal => {}
                other => return Ok(other),
            }
        }
        Ok(Flow::Normal)
    }

    fn exec(&mut self, stmt: &Stmt, env: EnvRef) -> Result<Flow, WingError> {
        self.tick()?;
        match stmt {
            Stmt::Block(stmts) => self.exec_block(stmts, Env::child(&env)),
            Stmt::Let(name, e) => {
                let v = self.eval(e, env.clone())?;
                env.borrow_mut().define(name, v);
                Ok(Flow::Normal)
            }
            Stmt::Assign(name, e) => {
                let v = self.eval(e, env.clone())?;
                env.borrow_mut().assign(name, v);
                Ok(Flow::Normal)
            }
            Stmt::If(cond, then, els) => {
                if self.eval(cond, env.clone())?.is_truthy() {
                    self.exec_block(then, Env::child(&env))
                } else if let Some(els) = els {
                    self.exec_block(els, Env::child(&env))
                } else {
                    Ok(Flow::Normal)
                }
            }
            Stmt::While(cond, body) => {
                while self.eval(cond, env.clone())?.is_truthy() {
                    self.tick()?;
                    match self.exec_block(body, Env::child(&env))? {
                        Flow::Break => break,
                        Flow::Normal | Flow::Continue => {}
                        Flow::Return(v) => return Ok(Flow::Return(v)),
                    }
                }
                Ok(Flow::Normal)
            }
            Stmt::For(name, iter, body) => {
                let items = match self.eval(iter, env.clone())? {
                    Value::List(v) => v,
                    other => {
                        return Err(WingError::new(
                            format!("'for' butuh list, dapat {}", other.type_name()),
                            0,
                        ))
                    }
                };
                for item in items {
                    self.tick()?;
                    let scope = Env::child(&env);
                    scope.borrow_mut().define(name, item);
                    match self.exec_block(body, scope)? {
                        Flow::Break => break,
                        Flow::Normal | Flow::Continue => {}
                        Flow::Return(v) => return Ok(Flow::Return(v)),
                    }
                }
                Ok(Flow::Normal)
            }
            Stmt::Fn(name, params, body) => {
                let f = Func {
                    name: name.clone(),
                    params: params.clone(),
                    body: body.clone(),
                    env: env.clone(),
                };
                env.borrow_mut().define(name, Value::Func(Rc::new(f)));
                Ok(Flow::Normal)
            }
            Stmt::Return(e) => {
                let v = match e {
                    Some(e) => self.eval(e, env)?,
                    None => Value::Null,
                };
                Ok(Flow::Return(v))
            }
            Stmt::Break => Ok(Flow::Break),
            Stmt::Continue => Ok(Flow::Continue),
            Stmt::Expr(e) => {
                self.eval(e, env)?;
                Ok(Flow::Normal)
            }
        }
    }

    fn eval(&mut self, e: &Expr, env: EnvRef) -> Result<Value, WingError> {
        self.tick()?;
        match e {
            Expr::Num(n) => Ok(Value::Num(*n)),
            Expr::Str(s) => Ok(Value::Str(s.clone())),
            Expr::Bool(b) => Ok(Value::Bool(*b)),
            Expr::Null => Ok(Value::Null),
            Expr::Ident(name) => env
                .borrow()
                .get(name)
                .ok_or_else(|| WingError::new(format!("nama tak dikenal: {name}"), 0)),
            Expr::List(items) => {
                let mut vals = Vec::with_capacity(items.len());
                for it in items {
                    vals.push(self.eval(it, env.clone())?);
                }
                Ok(Value::List(vals))
            }
            Expr::Unary(op, x) => {
                let v = self.eval(x, env)?;
                match op.as_str() {
                    "-" => v
                        .as_num()
                        .map(|n| Value::Num(-n))
                        .ok_or_else(|| WingError::new("'-' butuh angka", 0)),
                    "!" => Ok(Value::Bool(!v.is_truthy())),
                    o => Err(WingError::new(format!("operator unary '{o}'"), 0)),
                }
            }
            Expr::Binary(op, a, b) => self.eval_binary(op, a, b, env),
            Expr::Call(callee, args) => {
                let f = self.eval(callee, env.clone())?;
                let mut vals = Vec::with_capacity(args.len());
                for a in args {
                    vals.push(self.eval(a, env.clone())?);
                }
                self.call_value(&f, &vals)
            }
            Expr::Index(obj, idx) => {
                let o = self.eval(obj, env.clone())?;
                let i = self.eval(idx, env)?;
                match o {
                    Value::List(items) => {
                        let n = self
                            .eval(&Expr::Num(i.as_num().ok_or_else(|| {
                                WingError::new("indeks harus angka", 0)
                            })?), Env::new_root())?
                            .as_num()
                            .unwrap() as usize;
                        items
                            .get(n)
                            .cloned()
                            .ok_or_else(|| WingError::new(format!("indeks {n} di luar batas"), 0))
                    }
                    other => Err(WingError::new(
                        format!("{} tak bisa diindeks", other.type_name()),
                        0,
                    )),
                }
            }
            Expr::Field(_, name) => {
                Err(WingError::new(format!("akses field '.{name}' belum didukung"), 0))
            }
            Expr::Func(params, body) => {
                let f = Func {
                    name: "<anon>".to_string(),
                    params: params.clone(),
                    body: body.clone(),
                    env: env.clone(),
                };
                Ok(Value::Func(Rc::new(f)))
            }
        }
    }

    fn eval_binary(
        &mut self,
        op: &str,
        a: &Expr,
        b: &Expr,
        env: EnvRef,
    ) -> Result<Value, WingError> {
        let va = self.eval(a, env.clone())?;
        // `&&`/`||` hubung-singkat.
        match op {
            "&&" => {
                if !va.is_truthy() {
                    return Ok(Value::Bool(false));
                }
                return Ok(Value::Bool(self.eval(b, env)?.is_truthy()));
            }
            "||" => {
                if va.is_truthy() {
                    return Ok(Value::Bool(true));
                }
                return Ok(Value::Bool(self.eval(b, env)?.is_truthy()));
            }
            _ => {}
        }
        let vb = self.eval(b, env)?;

        if op == "==" {
            return Ok(Value::Bool(self.value_eq(&va, &vb)));
        }
        if op == "!=" {
            return Ok(Value::Bool(!self.value_eq(&va, &vb)));
        }
        if op == "+" {
            if let (Value::Str(s), v) = (&va, &vb) {
                return Ok(Value::Str(format!("{s}{v}")));
            }
            if matches!(va, Value::Str(_)) || matches!(vb, Value::Str(_)) {
                return Ok(Value::Str(format!("{va}{vb}")));
            }
        }

        let (na, nb) = match (&va, &vb) {
            (Value::Num(x), Value::Num(y)) => (*x, *y),
            _ => {
                return Err(WingError::new(
                    format!("operator '{op}' butuh angka (dapat {} dan {})", va.type_name(), vb.type_name()),
                    0,
                ))
            }
        };
        let res = match op {
            "+" => na + nb,
            "-" => na - nb,
            "*" => na * nb,
            "/" => {
                if nb == 0.0 {
                    return Err(WingError::new("pembagian dengan nol", 0));
                }
                na / nb
            }
            "%" => na % nb,
            "<" => return Ok(Value::Bool(na < nb)),
            ">" => return Ok(Value::Bool(na > nb)),
            "<=" => return Ok(Value::Bool(na <= nb)),
            ">=" => return Ok(Value::Bool(na >= nb)),
            o => return Err(WingError::new(format!("operator tak dikenal '{o}'"), 0)),
        };
        Ok(Value::Num(res))
    }

    fn value_eq(&self, a: &Value, b: &Value) -> bool {
        match (a, b) {
            (Value::Null, Value::Null) => true,
            (Value::Bool(x), Value::Bool(y)) => x == y,
            (Value::Num(x), Value::Num(y)) => x == y,
            (Value::Str(x), Value::Str(y)) => x == y,
            (Value::List(x), Value::List(y)) => {
                x.len() == y.len() && x.iter().zip(y).all(|(p, q)| self.value_eq(p, q))
            }
            (Value::Node(x), Value::Node(y)) => x == y,
            _ => false,
        }
    }

    /// Panggil sebuah nilai (fungsi pengguna atau built-in).
    pub fn call_value(&mut self, f: &Value, args: &[Value]) -> Result<Value, WingError> {
        match f {
            Value::Func(func) => self.call_func(func.clone(), args),
            Value::Builtin(name) => self.call_builtin(name, args),
            other => Err(WingError::new(
                format!("{} bukan fungsi", other.type_name()),
                0,
            )),
        }
    }

    fn call_func(&mut self, func: Rc<Func>, args: &[Value]) -> Result<Value, WingError> {
        if args.len() != func.params.len() {
            return Err(WingError::new(
                format!(
                    "{}() butuh {} argumen, dapat {}",
                    func.name,
                    func.params.len(),
                    args.len()
                ),
                0,
            ));
        }
        let scope = Env::child(&func.env);
        for (name, val) in func.params.iter().zip(args) {
            scope.borrow_mut().define(name, val.clone());
        }
        match self.exec_block(&func.body, scope)? {
            Flow::Return(v) => Ok(v),
            _ => Ok(Value::Null),
        }
    }

    fn call_builtin(&mut self, name: &str, args: &[Value]) -> Result<Value, WingError> {
        let arg = |i: usize| -> Option<&Value> { args.get(i) };
        match name {
            "print" => {
                let s = args
                    .iter()
                    .map(|v| v.to_string())
                    .collect::<Vec<_>>()
                    .join(" ");
                self.out.push(s);
                Ok(Value::Null)
            }
            "str" => Ok(Value::Str(arg(0).map(|v| v.to_string()).unwrap_or_default())),
            "num" => match arg(0) {
                Some(Value::Num(n)) => Ok(Value::Num(*n)),
                Some(Value::Str(s)) => s
                    .trim()
                    .parse::<f64>()
                    .map(Value::Num)
                    .map_err(|_| WingError::new(format!("'{s}' bukan angka"), 0)),
                _ => Ok(Value::Null),
            },
            "len" => match arg(0) {
                Some(Value::Str(s)) => Ok(Value::Num(s.chars().count() as f64)),
                Some(Value::List(l)) => Ok(Value::Num(l.len() as f64)),
                _ => Err(WingError::new("len() butuh string/list", 0)),
            },
            "text" => {
                let s = arg(0).map(|v| v.to_string()).unwrap_or_default();
                Ok(Value::Node(Rc::new(Node::new("text").label(s))))
            }
            "button" => {
                let label = arg(0).map(|v| v.to_string()).unwrap_or_default();
                let action = arg(1).cloned();
                let mut n = Node::new("button").label(label);
                n.action = action;
                Ok(Value::Node(Rc::new(n)))
            }
            "column" | "row" => {
                let children = match arg(0) {
                    Some(Value::List(items)) => items
                        .iter()
                        .map(|v| match v {
                            Value::Node(n) => Ok((**n).clone()),
                            other => {
                                Err(WingError::new(
                                    format!("{name}() butuh UI, dapat {}", other.type_name()),
                                    0,
                                ))
                            }
                        })
                        .collect::<Result<Vec<_>, _>>()?,
                    _ => return Err(WingError::new(format!("{name}() butuh list UI"), 0)),
                };
                Ok(Value::Node(Rc::new(Node::new(name).children(children))))
            }
            "spacer" => Ok(Value::Node(Rc::new(Node::new("spacer")))),
            other => Err(WingError::new(format!("built-in tak dikenal: {other}"), 0)),
        }
    }
}
