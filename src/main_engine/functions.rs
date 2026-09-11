use crate::{main_engine::simplify::EngineError, parser::driver::Expr};
pub mod fn_power;

#[derive(Default)]
pub struct Registry {
    map: std::collections::HashMap<String, Box<dyn MathFunction>>,
}

impl Registry {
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
    let mut reg = Registry::default();
    reg.register(make_function("pow", Arity::Exact(2), fn_power::eval_pow));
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
            Arity::Range(low, high) => (low..high).contains(&&(args as u32)),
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

pub trait MathFunction {
    fn name(&self) -> &str;
    fn arity(&self) -> Arity;
    fn eval(&self, args: &[Expr]) -> Result<Expr, EngineError>;
    fn derivative(&self, args: &[Expr], wrt: &str) -> Expr {
        let _ = wrt;
        Expr::Function(self.name().to_string(), args.to_vec())
    }
}

#[derive(Clone, Copy)]
pub struct SimpleFunction {
    pub name: &'static str,
    pub arity: Arity,
    pub eval: fn(&[Expr]) -> Result<Expr, EngineError>,
}

pub fn make_function(
    name: &'static str,
    arity: Arity,
    eval: fn(&[Expr]) -> Result<Expr, EngineError>,
) -> SimpleFunction {
    SimpleFunction { name, arity, eval }
}

impl MathFunction for SimpleFunction {
    fn name(&self) -> &str {
        self.name
    }
    fn arity(&self) -> Arity {
        self.arity
    }
    fn eval(&self, args: &[Expr]) -> Result<Expr, EngineError> {
        (self.eval)(args)
    }
    // derivative inherits the trait default
}
