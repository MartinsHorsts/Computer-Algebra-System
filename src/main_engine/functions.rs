use crate::main_engine::functions::fn_inverse_trig::{arccos_definition, arcsin_definition, arctan_definition};
use crate::main_engine::functions::fn_logs::*;
use crate::main_engine::functions::fn_trig::{cos_definition, sin_definition, tan_definition};
use crate::main_engine::simplify::EngineError;
use crate::parser::driver::Expr;
use std::collections::HashMap;

pub mod fn_logs;
pub mod fn_power;
pub mod fn_trig;
pub mod fn_inverse_trig;

pub struct Registry {
    map: HashMap<String, Box<dyn MathFunction>>,
}

impl Default for Registry {
    fn default() -> Self {
        default_registry()
    }
}

impl Registry {
    pub fn new() -> Self {
        Self {
            map: HashMap::new(),
        }
    }

    pub fn register(&mut self, f: impl MathFunction + 'static) {
        let key = f.name().to_ascii_lowercase();
        assert!(
            !self.map.contains_key(&key),
            "Duplicate function name {key}"
        );
        self.map.insert(key, Box::new(f));
    }

    pub fn get(&self, name: &str) -> Option<&dyn MathFunction> {
        self.map.get(&name.to_ascii_lowercase()).map(|b| b.as_ref())
    }
}

pub fn default_registry() -> Registry {
    let mut reg = Registry::new();
    reg.register(make_function(
        "pow",
        Arity::Exact(2),
        fn_power::eval_pow,
        None,
    ));
    reg.register(ln_definition());
    reg.register(log_definition());
    reg.register(log2_definition());
    reg.register(logk_definition());
    reg.register(sin_definition());
    reg.register(cos_definition());
    reg.register(tan_definition());
    reg.register(arcsin_definition());
    reg.register(arccos_definition());
    reg.register(arctan_definition());
    reg
}

#[derive(Clone, Copy)]
pub enum Arity {
    Exact(u32),
    Range(u32, u32),
    Variadic,
}

impl Arity {
    pub fn accepts(&self, args: usize) -> bool {
        match self {
            Arity::Exact(n) => args == *n as usize,
            Arity::Range(low, high) => (*low..=*high).contains(&(args as u32)),
            Arity::Variadic => true,
        }
    }

    pub fn description(&self) -> String {
        match self {
            Arity::Exact(n) => format!("Exactly {n}"),
            Arity::Range(low, high) => format!("{low} to {high}"),
            Arity::Variadic => "Any number".to_string(),
        }
    }
}

pub type InvertFn =
    fn(args: &[Expr], target_idx: usize, rhs: &Expr) -> Result<Vec<Expr>, EngineError>;

pub trait MathFunction {
    fn name(&self) -> &str;
    fn arity(&self) -> Arity;
    fn eval(&self, args: &[Expr]) -> Result<Expr, EngineError>;

    fn derivative(&self, args: &[Expr], wrt: &str) -> Expr {
        let _ = wrt;
        Expr::Function(self.name().to_string(), args.to_vec())
    }

    fn invert(
        &self,
        _args: &[Expr],
        _target_idx: usize,
        _rhs: &Expr,
    ) -> Result<Vec<Expr>, EngineError> {
        Ok(vec![])
    }
}

#[derive(Clone, Copy)]
pub struct Function {
    pub name: &'static str,
    pub arity: Arity,
    pub eval: fn(&[Expr]) -> Result<Expr, EngineError>,
    pub invert: Option<InvertFn>,
}

pub fn make_function(
    name: &'static str,
    arity: Arity,
    eval: fn(&[Expr]) -> Result<Expr, EngineError>,
    invert: Option<InvertFn>,
) -> Function {
    Function {
        name,
        arity,
        eval,
        invert,
    }
}

impl MathFunction for Function {
    fn name(&self) -> &str {
        self.name
    }

    fn arity(&self) -> Arity {
        self.arity
    }

    fn eval(&self, args: &[Expr]) -> Result<Expr, EngineError> {
        (self.eval)(args)
    }

    fn invert(
        &self,
        args: &[Expr],
        target_idx: usize,
        rhs: &Expr,
    ) -> Result<Vec<Expr>, EngineError> {
        match self.invert {
            Some(invert_fn) => invert_fn(args, target_idx, rhs),
            None => Ok(vec![]),
        }
    }
}
