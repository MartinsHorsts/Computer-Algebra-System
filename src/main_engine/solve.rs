use std::collections::BTreeSet;

use crate::EngineError;
use crate::big_num::gcd::*;
use crate::big_num::types::*;
use crate::main_engine::functions::Registry;
use crate::main_engine::inverse::{bigint_to_u32, isolate_variables};
use crate::main_engine::simplify::simplify;
use crate::parser::driver::*;

pub enum EngineOutput {
    Simplified(Expr),
    Solutions { var: String, roots: Vec<Expr> },
    Identity,
    NoSolution,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Polynomial {
    coefficients: Vec<BigRational>,
}

impl Polynomial {
    fn new(coefficients: Vec<BigRational>) -> Self {
        let mut p = Self { coefficients };
        p.trim();
        return p;
    }

    fn constant(c: BigRational) -> Self {
        Self::new(vec![c])
    }

    fn trim(&mut self) {
        while self
            .coefficients
            .last()
            .is_some_and(|c| c.sign == Sign::Zero)
        {
            self.coefficients.pop();
        }
    }

    fn is_zero(&self) -> bool {
        return self.coefficients.is_empty();
    }

    fn degree(&self) -> usize {
        return self.coefficients.len().saturating_sub(1);
    }

    fn negate(&self) -> Self {
        Self::new(self.coefficients.iter().map(negate_rational).collect())
    }

    fn add(&self, other: &Self) -> Self {
        let max_len = self.coefficients.len().max(other.coefficients.len());
        let mut result = Vec::with_capacity(max_len);
        for i in 0..max_len {
            let a = self
                .coefficients
                .get(i)
                .cloned()
                .unwrap_or_else(BigRational::zero);
            let b = other
                .coefficients
                .get(i)
                .cloned()
                .unwrap_or_else(BigRational::zero);
            result.push(a + b);
        }
        return Self::new(result);
    }

    fn sub(&self, other: &Self) -> Self {
        self.add(&other.negate())
    }

    fn mul(&self, other: &Self) -> Self {
        if self.is_zero() || other.is_zero() {
            return Self::new(vec![]);
        }
        let mut result =
            vec![BigRational::zero(); self.coefficients.len() + other.coefficients.len() - 1];
        for (i, a) in self.coefficients.iter().enumerate() {
            for (j, b) in other.coefficients.iter().enumerate() {
                result[i + j] = result[i + j].clone() + (a.clone() * b.clone());
            }
        }

        return Self::new(result);
    }

    fn pow(&self, mut exp: u32) -> Self {
        let mut result = Self::constant(BigRational::one());
        let mut base = self.clone();
        while exp > 0 {
            if exp % 2 == 1 {
                result = result.mul(&base);
            }
            base = base.mul(&base);
            exp /= 2;
        }
        return result;
    }

    fn eval(&self, x: &BigRational) -> BigRational {
        let mut total = BigRational::zero();
        for coefficient in self.coefficients.iter().rev() {
            total = (total * x.clone()) + coefficient.clone();
        }
        return total;
    }

    fn deflate(&mut self, r: &BigRational) {
        let n = self.coefficients.len();
        if n <= 1 {
            self.coefficients.clear();
            return;
        }
        let mut new_coefficients = vec![BigRational::zero(); n - 1];
        let mut carry = self.coefficients[n - 1].clone();
        for i in (0..n - 1).rev() {
            new_coefficients[i] = carry.clone();
            carry = self.coefficients[i].clone() + (carry * r.clone());
        }
        self.coefficients = new_coefficients;
        self.trim();
    }

    pub fn extract_rational_roots(&mut self) -> Vec<BigRational> {
        let mut roots = Vec::new();

        'outer: while self.degree() >= 3 {
            if self.coefficients[0].sign == Sign::Zero {
                let zero = BigRational::zero();
                roots.push(zero);
                self.coefficients.remove(0);
                self.trim();
                continue;
            }

            let mut denominator_lcm = BigInt::one();
            for coefficient in &self.coefficients {
                if coefficient.sign != Sign::Zero {
                    denominator_lcm = lcm(denominator_lcm.clone(), coefficient.denominator.clone());
                }
            }

            let c0 = &self.coefficients[0];
            let cn = self.coefficients.last().unwrap();
            let (a0_abs, _) =
                (c0.numerator.clone() * denominator_lcm.clone()) / c0.denominator.clone();
            let (an_abs, _) = (cn.numerator.clone() * denominator_lcm) / cn.denominator.clone();

            let p_factors = find_positive_divisors(&a0_abs);
            let q_factors = find_positive_divisors(&an_abs);

            for p in &p_factors {
                for q in &q_factors {
                    if gcd(p.clone(), q.clone()) != BigInt::one() {
                        continue;
                    }

                    for sign in [Sign::Positive, Sign::Negative] {
                        let candidate = BigRational {
                            sign,
                            numerator: p.clone(),
                            denominator: q.clone(),
                        };

                        if self.eval(&candidate).sign == Sign::Zero {
                            while self.degree() >= 1 && self.eval(&candidate).sign == Sign::Zero {
                                roots.push(candidate.clone());
                                self.deflate(&candidate);
                            }
                            continue 'outer;
                        }
                    }
                }
            }

            break;
        }

        return roots;
    }
}

fn negate_rational(rational: &BigRational) -> BigRational {
    let mut copy = rational.clone();
    copy.sign = match rational.sign {
        Sign::Positive => Sign::Negative,
        Sign::Negative => Sign::Positive,
        Sign::Zero => Sign::Zero,
    };
    copy
}

#[derive(Debug, Clone)]
struct RationalPolynomial {
    numerator: Polynomial,
    denominator: Polynomial,
    restrictions: Vec<Polynomial>,
}

impl RationalPolynomial {
    fn from_polynomial(numerator: Polynomial) -> Self {
        Self {
            numerator,
            denominator: Polynomial::constant(BigRational::one()),
            restrictions: Vec::new(),
        }
    }
}

impl std::fmt::Display for EngineOutput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EngineOutput::Simplified(expr) => return write!(f, "{}", expr),
            EngineOutput::Solutions { var, roots } => {
                let mut roots_string: String = "".to_string();
                for root in roots.into_iter() {
                    if roots_string != "".to_string() {
                        roots_string.push_str(", ");
                    }
                    roots_string.push_str(&root.to_string());
                }
                return write!(f, "{} = {}", var, roots_string);
            }
            EngineOutput::Identity => return write!(f, "Statement is always true"),
            EngineOutput::NoSolution => return write!(f, "No solutions found"),
        }
    }
}

pub fn solve(ast: &Expr, registry: &Registry) -> Result<EngineOutput, EngineError> {
    let Expr::Equation(lhs, rhs) = ast else {
        let simplified = simplify(ast.clone(), registry)?;
        return Ok(EngineOutput::Simplified(simplified));
    };

    let clean_lhs = simplify((**lhs).clone(), registry)?;
    let clean_rhs = simplify((**rhs).clone(), registry)?;

    let Some(target_var) = detect_target_variable(&clean_lhs, &clean_rhs)? else {
        return if clean_lhs == clean_rhs {
            Ok(EngineOutput::Identity)
        } else {
            Ok(EngineOutput::NoSolution)
        };
    };

    let lhs_count = clean_lhs.count_var_occurances(&target_var);
    let rhs_count = clean_rhs.count_var_occurances(&target_var);
    let total_occurances = lhs_count + rhs_count;

    let mut roots = if total_occurances == 1 {
        let (var_side, const_side) = if lhs_count == 1 {
            (clean_lhs, clean_rhs)
        } else {
            (clean_rhs, clean_lhs)
        };

        isolate_variables(var_side, const_side, &target_var, registry)?
    } else {
        let zero_form = Expr::BinaryOp(
            "MINUS".to_string(),
            Box::new(clean_lhs),
            Box::new(clean_rhs),
        );

        return solve_multi_occurance(zero_form, &target_var, registry);
    };

    deduplicate_roots(&mut roots);

    if roots.is_empty() {
        return Ok(EngineOutput::NoSolution);
    } else {
        return Ok(EngineOutput::Solutions {
            var: target_var.to_string(),
            roots,
        });
    }
}

fn detect_target_variable(lhs: &Expr, rhs: &Expr) -> Result<Option<String>, EngineError> {
    let mut vars = BTreeSet::new();
    collect_variables(lhs, &mut vars);
    collect_variables(rhs, &mut vars);

    match vars.len() {
        0 => Ok(None),
        1 => Ok(vars.into_iter().next()),
        _ => {
            if vars.contains("x") {
                Ok(Some("x".to_string()))
            } else {
                Ok(vars.into_iter().next())
            }
        }
    }
}

fn collect_variables(expr: &Expr, vars: &mut BTreeSet<String>) {
    if let Expr::Variable(name) = expr {
        vars.insert(name.clone());
    }
    expr.for_each_child_ref(|child| collect_variables(child, vars));
}

fn deduplicate_roots(roots: &mut Vec<Expr>) {
    let mut unique = Vec::with_capacity(roots.len());
    for root in roots.drain(..) {
        if !unique.contains(&root) {
            unique.push(root);
        }
    }
    *roots = unique
}

impl Expr {
    fn convert_zero_form(&self) -> Option<Expr> {
        if let Expr::Equation(lhs, rhs) = self {
            if matches!(rhs.as_ref(), Expr::Number(Number::Int(n)) if *n == BigInt::zero()) {
                return Some((**lhs).clone());
            }

            Some(Expr::BinaryOp(
                "MINUS".to_string(),
                lhs.clone(),
                rhs.clone(),
            ))
        } else {
            None
        }
    }
}

fn solve_multi_occurance(
    zero_form: Expr,
    target_var: &str,
    registry: &Registry,
) -> Result<EngineOutput, EngineError> {
    let Some(rational_polynomial) = expr_to_rational_polynomial(&zero_form, target_var, registry)?
    else {
        return Ok(EngineOutput::NoSolution);
    };

    if rational_polynomial.numerator.is_zero() {
        return Ok(EngineOutput::Identity);
    }

    if rational_polynomial.numerator.degree() == 0 {
        return Ok(EngineOutput::NoSolution);
    }

    let candidate_roots = solve_polynomial(&rational_polynomial.numerator, registry)?;

    let mut valid_roots = Vec::new();
    for root in candidate_roots {
        if !violates_restrictions(
            &root,
            &rational_polynomial.denominator,
            &rational_polynomial.restrictions,
        ) {
            valid_roots.push(root);
        }
    }

    deduplicate_roots(&mut valid_roots);

    if valid_roots.is_empty() {
        return Ok(EngineOutput::NoSolution);
    } else {
        return Ok(EngineOutput::Solutions {
            var: target_var.to_string(),
            roots: valid_roots,
        });
    }
}

fn expr_to_rational_polynomial(
    expr: &Expr,
    var: &str,
    registry: &Registry,
) -> Result<Option<RationalPolynomial>, EngineError> {
    match expr {
        Expr::Number(n) => Ok(Some(RationalPolynomial::from_polynomial(
            Polynomial::constant(n.to_rational()),
        ))),

        Expr::Variable(name) if name == var => {
            let x_polynomial = Polynomial::new(vec![BigRational::zero(), BigRational::one()]);
            Ok(Some(RationalPolynomial::from_polynomial(x_polynomial)))
        }

        Expr::Variable(_) => Ok(None),

        Expr::UnaryOp(op, inner) => {
            let Some(mut rational_polynomial) = expr_to_rational_polynomial(inner, var, registry)?
            else {
                return Ok(None);
            };
            if op == "MINUS" {
                rational_polynomial.numerator = rational_polynomial.numerator.negate();
            }

            Ok(Some(rational_polynomial))
        }

        Expr::BinaryOp(op, left, right) => {
            if op == "EXP" {
                let Some(base_rational_polynomial) =
                    expr_to_rational_polynomial(left, var, registry)?
                else {
                    return Ok(None);
                };

                let clean_exp = simplify((**right).clone(), registry)?;
                let exp_num = match clean_exp {
                    Expr::Number(Number::Rational(r)) => r.normalise().check_if_int(),
                    Expr::Number(n) => n,
                    _ => return Ok(None),
                };

                let Number::Int(exp_int) = exp_num else {
                    return Ok(None);
                };

                return pow_rational_polynomial(base_rational_polynomial, &exp_int);
            }

            let Some(lhs) = expr_to_rational_polynomial(left, var, registry)? else {
                return Ok(None);
            };

            let Some(rhs) = expr_to_rational_polynomial(right, var, registry)? else {
                return Ok(None);
            };

            let mut restrictions = lhs.restrictions;
            restrictions.extend(rhs.restrictions);

            match op.as_str() {
                "PLUS" => {
                    let numerator = lhs
                        .numerator
                        .mul(&rhs.denominator)
                        .add(&rhs.numerator.mul(&lhs.denominator));
                    let denominator = lhs.denominator.mul(&rhs.denominator);

                    Ok(Some(RationalPolynomial {
                        numerator,
                        denominator,
                        restrictions,
                    }))
                }

                "MINUS" => {
                    let numerator = lhs
                        .numerator
                        .mul(&rhs.denominator)
                        .sub(&rhs.numerator.mul(&lhs.denominator));
                    let denominator = lhs.denominator.mul(&rhs.denominator);
                    Ok(Some(RationalPolynomial {
                        numerator,
                        denominator,
                        restrictions,
                    }))
                }

                "MULT" => {
                    let numerator = lhs.numerator.mul(&rhs.numerator);
                    let denominator = lhs.denominator.mul(&rhs.denominator);
                    Ok(Some(RationalPolynomial {
                        numerator,
                        denominator,
                        restrictions,
                    }))
                }

                "DIV" => {
                    if rhs.numerator.is_zero() {
                        return Ok(None); // Division by zero
                    }
                    if rhs.numerator.degree() > 0 {
                        restrictions.push(rhs.numerator.clone());
                    }
                    let numerator = lhs.numerator.mul(&rhs.denominator);
                    let denominator = lhs.denominator.mul(&rhs.numerator);
                    Ok(Some(RationalPolynomial {
                        numerator,
                        denominator,
                        restrictions,
                    }))
                }

                _ => return Ok(None),
            }
        }

        _ => return Ok(None),
    }
}

fn pow_rational_polynomial(
    mut base: RationalPolynomial,
    exp: &BigInt,
) -> Result<Option<RationalPolynomial>, EngineError> {
    if exp.sign == Sign::Zero {
        return Ok(Some(RationalPolynomial::from_polynomial(
            Polynomial::constant(BigRational::one()),
        )));
    }

    let abs_int = BigInt {
        sign: Sign::Positive,
        data: exp.data.clone(),
    };

    let Some(k) = bigint_to_u32(&abs_int) else {
        return Ok(None);
    };

    if exp.sign == Sign::Negative {
        if base.numerator.is_zero() {
            return Ok(None);
        }
        if base.numerator.degree() > 0 {
            base.restrictions.push(base.numerator.clone());
        }

        std::mem::swap(&mut base.numerator, &mut base.denominator);
    }

    base.numerator = base.numerator.pow(k);
    base.denominator = base.denominator.pow(k);
    return Ok(Some(base));
}

fn solve_polynomial(
    polynomial: &Polynomial,
    registry: &Registry,
) -> Result<Vec<Expr>, EngineError> {
    let mut p = polynomial.clone();
    let mut roots = Vec::new();

    while !p.is_zero() && p.coefficients[0].sign == Sign::Zero {
        roots.push(Expr::Number(Number::Int(BigInt::zero())));
        p.coefficients.remove(0);
        p.trim();
    }

    if p.degree() >= 3 {
        let rational_roots = p.extract_rational_roots();
        for root in rational_roots {
            roots.push(Expr::Number(Number::Rational(root)));
        }
    }

    match p.degree() {
        0 => {}
        1 => {
            let c0 = &p.coefficients[0];
            let c1 = &p.coefficients[1];
            let root = negate_rational(c0) / c1.clone();
            roots.push(Expr::Number(root.check_if_int()));
        }
        2 => {
            let c = p.coefficients[0].clone();
            let b = p.coefficients[1].clone();
            let a = p.coefficients[2].clone();

            let two = BigRational::cast_unsigned(2);
            let four = BigRational::cast_unsigned(4);
            let two_a = two * a.clone();
            let negative_b = negate_rational(&b);

            let discriminant = (b.clone() * b) - (four * a * c);

            match discriminant.sign {
                Sign::Negative => {}

                Sign::Zero => {
                    let root = negative_b / two_a;
                    roots.push(Expr::Number(root.check_if_int()));
                }

                Sign::Positive => {
                    if let Some(sqrt_d) = discriminant.nth_root_exact(2) {
                        let r1 = (negative_b.clone() + sqrt_d.clone()) / two_a.clone();
                        let r2 = (negative_b - sqrt_d) / two_a;

                        roots.push(Expr::Number(r1.check_if_int()));
                        roots.push(Expr::Number(r2.check_if_int()));
                    } else {
                        let half = BigRational {
                            sign: Sign::Positive,
                            numerator: BigInt::one(),
                            denominator: BigInt::cast_unsigned(2),
                        };

                        let sqrt_expr = Expr::BinaryOp(
                            "EXP".to_string(),
                            Box::new(Expr::Number(Number::Rational(discriminant))),
                            Box::new(Expr::Number(Number::Rational(half))),
                        );

                        let negative_b_expr = Expr::Number(Number::Rational(negative_b));
                        let two_a_expr = Expr::Number(Number::Rational(two_a));

                        let r1 = Expr::BinaryOp(
                            "DIV".to_string(),
                            Box::new(Expr::BinaryOp(
                                "PLUS".to_string(),
                                Box::new(negative_b_expr.clone()),
                                Box::new(sqrt_expr.clone()),
                            )),
                            Box::new(two_a_expr.clone()),
                        );

                        let r2 = Expr::BinaryOp(
                            "DIV".to_string(),
                            Box::new(Expr::BinaryOp(
                                "MINUS".to_string(),
                                Box::new(negative_b_expr.clone()),
                                Box::new(sqrt_expr.clone()),
                            )),
                            Box::new(two_a_expr.clone()),
                        );

                        roots.push(simplify(r1, registry)?);
                        roots.push(simplify(r2, registry)?);
                    }
                }
            }
        }
        _ => {}
    }

    Ok(roots)
}

fn violates_restrictions(
    root: &Expr,
    main_denominator: &Polynomial,
    restrictions: &[Polynomial],
) -> bool {
    if let Expr::Number(n) = root {
        let r = n.to_rational();
        if main_denominator.eval(&r).sign == Sign::Zero {
            return true;
        }
        return restrictions.iter().any(|p| p.eval(&r).sign == Sign::Zero);
    }

    return false;
}

fn find_positive_divisors(n: &BigInt) -> Vec<BigInt> {
    if n.sign == Sign::Zero || *n == BigInt::zero() {
        return vec![];
    }

    let mut small_divs = Vec::new();
    let mut large_divs = Vec::new();

    let mut d = BigInt::one();
    let one = BigInt::one();
    let max_trials = 10_000u32;
    let mut steps = 0;

    while d.clone() * d.clone() <= *n && steps < max_trials {
        let rem = n.clone() % d.clone();
        if rem.sign == Sign::Zero || rem == BigInt::zero() {
            small_divs.push(d.clone());
            let (quotient, _) = n.clone() / d.clone();
            if quotient != d {
                large_divs.push(quotient);
            }
        }

        d = d + one.clone();
        steps += 1;
    }

    small_divs.extend(large_divs.into_iter().rev());
    return small_divs;
}
