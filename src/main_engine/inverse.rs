use crate::{
    big_num::types::*,
    main_engine::{
        functions::{Registry, fn_logs::exact_rational_log},
        simplify::simplify,
        types::*,
    },
    parser::driver::*,
};

pub fn isolate_variables(
    lhs: Expr,
    rhs: Expr,
    var: &str,
    registry: &Registry,
) -> Result<Vec<Expr>, EngineError> {
    match lhs {
        Expr::Variable(name) if name == var => {
            let simplified_rhs = simplify(rhs, registry)?;
            return Ok(vec![simplified_rhs]);
        }
        Expr::BinaryOp(op, left, right) => {
            let left_has_var = left.contains_var(var);

            match (op.as_str(), left_has_var) {
                ("PLUS", true) => {
                    let new_rhs = Expr::BinaryOp("MINUS".to_string(), Box::new(rhs), right);
                    return isolate_variables(*left, new_rhs, var, registry);
                }
                ("PLUS", false) => {
                    let new_rhs = Expr::BinaryOp("MINUS".to_string(), Box::new(rhs), left);
                    return isolate_variables(*right, new_rhs, var, registry);
                }

                ("MINUS", true) => {
                    let new_rhs = Expr::BinaryOp("PLUS".to_string(), Box::new(rhs), right);
                    return isolate_variables(*left, new_rhs, var, registry);
                }
                ("MINUS", false) => {
                    let new_rhs = Expr::BinaryOp("MINUS".to_string(), left, Box::new(rhs));
                    return isolate_variables(*right, new_rhs, var, registry);
                }

                ("MULT", true) => {
                    let c = simplify(*right, registry)?;
                    if is_zero_expr(&c) {
                        return Ok(vec![]);
                    }
                    let new_rhs = Expr::BinaryOp("DIV".to_string(), Box::new(rhs), Box::new(c));
                    return isolate_variables(*left, new_rhs, var, registry);
                }
                ("MULT", false) => {
                    let c = simplify(*left, registry)?;
                    if is_zero_expr(&c) {
                        return Ok(vec![]);
                    }
                    let new_rhs = Expr::BinaryOp("DIV".to_string(), Box::new(rhs), Box::new(c));
                    return isolate_variables(*right, new_rhs, var, registry);
                }

                ("DIV", true) => {
                    let new_rhs = Expr::BinaryOp("MULT".to_string(), Box::new(rhs), right);
                    return isolate_variables(*left, new_rhs, var, registry);
                }
                ("DIV", false) => {
                    let clean_rhs = simplify(rhs, registry)?;
                    if is_zero_expr(&clean_rhs) {
                        return Ok(vec![]);
                    }
                    let new_rhs = Expr::BinaryOp("DIV".to_string(), left, Box::new(clean_rhs));
                    return isolate_variables(*right, new_rhs, var, registry);
                }
                ("EXP", true) => {
                    return isolate_power_base(*left, *right, rhs, var, registry);
                }
                ("EXP", false) => {
                    return isolate_power_exponent(*left, *right, rhs, var, registry);
                }
                _ => unreachable!(),
            }
        }
        Expr::UnaryOp(op, inner) => match op.as_str() {
            "PLUS" => return isolate_variables(*inner, rhs, var, registry),
            "MINUS" => {
                let new_rhs = Expr::UnaryOp("MINUS".to_string(), Box::new(rhs));
                return isolate_variables(*inner, new_rhs, var, registry);
            }
            _ => unreachable!(),
        },
        Expr::Function(name, args) => {
            let Some(func) = registry.get(&name) else {
                return Ok(vec![]);
            };

            let Some(target_idx) = args.iter().position(|arg| arg.contains_var(var)) else {
                return Ok(vec![]);
            };

            let mut clean_args = args;
            for (i, arg) in clean_args.iter_mut().enumerate() {
                if i != target_idx {
                    *arg = simplify(arg.clone(), registry)?;
                }
            }
            let clean_rhs = simplify(rhs, registry)?;

            let candidate_rhs_list = func.invert(&clean_args, target_idx, &clean_rhs)?;

            let target_arg = clean_args[target_idx].clone();
            let mut all_roots = Vec::new();
            for new_rhs in candidate_rhs_list {
                let branch_roots = isolate_variables(target_arg.clone(), new_rhs, var, registry)?;
                all_roots.extend(branch_roots);
            }

            Ok(all_roots)
        }

        _ => unreachable!(),
    }
}

fn is_zero_expr(expr: &Expr) -> bool {
    match expr {
        Expr::Number(Number::Int(int)) => int.sign == Sign::Zero || *int == BigInt::zero(),
        Expr::Number(Number::Rational(rational)) => rational.sign == Sign::Zero,
        _ => false,
    }
}

pub fn isolate_power_base(
    base: Expr,
    exponent: Expr,
    rhs: Expr,
    var: &str,
    registry: &Registry,
) -> Result<Vec<Expr>, EngineError> {
    let clean_exp = simplify(exponent, registry)?;
    let mut clean_rhs = simplify(rhs, registry)?;

    let Expr::Number(exp_num) = clean_exp else {
        let one = Expr::Number(Number::Int(BigInt::one()));
        let inv_exp = Expr::BinaryOp("DIV".to_string(), Box::new(one), Box::new(clean_exp));
        let new_rhs = Expr::BinaryOp("EXP".to_string(), Box::new(clean_rhs), Box::new(inv_exp));
        return isolate_variables(base, new_rhs, var, registry);
    };

    let exp_rat = exp_num.to_rational();

    if exp_rat.sign == Sign::Zero {
        return Ok(vec![]);
    }

    if exp_rat.sign == Sign::Negative {
        if is_zero_expr(&clean_rhs) {
            return Ok(vec![]);
        }

        let one = Expr::Number(Number::Int(BigInt::one()));
        clean_rhs = simplify(
            Expr::BinaryOp("DIV".to_string(), Box::new(one), Box::new(clean_rhs)),
            registry,
        )?;
    }

    let p = &exp_rat.numerator;
    let q = &exp_rat.denominator;
    let p_is_even = is_even_bigint(p);
    let q_is_even = is_even_bigint(q);

    if let Expr::Number(rhs_num) = &clean_rhs {
        let rhs_rat = rhs_num.to_rational();

        match rhs_rat.sign {
            Sign::Zero => {
                let zero = Expr::Number(Number::Int(BigInt::zero()));
                return isolate_variables(base, zero, var, registry);
            }
            Sign::Negative => {
                if p_is_even || q_is_even {
                    return Ok(vec![]);
                }

                let abs_rhs = rhs_num.negate();
                let pos_root = eval_or_symbolic_rational_power(abs_rhs, q, p);
                let neg_root = negate_expr(pos_root, registry)?;
                return isolate_variables(base, neg_root, var, registry);
            }
            Sign::Positive => {
                let principal_root = eval_or_symbolic_rational_power(rhs_num.clone(), q, p);
                if p_is_even {
                    let neg_root = negate_expr(principal_root.clone(), registry)?;
                    let mut roots = isolate_variables(base.clone(), principal_root, var, registry)?;
                    let neg_branch = isolate_variables(base, neg_root, var, registry)?;
                    roots.extend(neg_branch);
                    return Ok(roots);
                } else {
                    return isolate_variables(base, principal_root, var, registry);
                }
            }
        }
    }

    let inv_rat = BigRational {
        sign: Sign::Positive,
        numerator: q.clone(),
        denominator: p.clone(),
    };

    let inv_exp_expr = Expr::Number(Number::Rational(inv_rat));

    let principal_root = Expr::BinaryOp(
        "EXP".to_string(),
        Box::new(clean_rhs),
        Box::new(inv_exp_expr),
    );

    if p_is_even {
        let neg_root = Expr::UnaryOp("MINUS".to_string(), Box::new(principal_root.clone()));
        let mut roots = isolate_variables(base.clone(), principal_root, var, registry)?;
        roots.extend(isolate_variables(base, neg_root, var, registry)?);
        return Ok(roots);
    } else {
        return isolate_variables(base, principal_root, var, registry);
    }
}

fn eval_or_symbolic_rational_power(val: Number, num_power: &BigInt, den_root: &BigInt) -> Expr {
    let rat = val.to_rational();

    if let (Some(root_n), Some(pow_n)) = (bigint_to_u32(den_root), bigint_to_u32(num_power)) {
        if let Some(exact_root) = rat.nth_root_exact(root_n) {
            let exact_res = exact_root.pow_u32(root_n);
            return Expr::Number(Number::Rational(exact_res));
        }
    }

    let exp_rat = BigRational {
        sign: Sign::Positive,
        numerator: num_power.clone(),
        denominator: den_root.clone(),
    };

    return Expr::BinaryOp(
        "EXP".to_string(),
        Box::new(Expr::Number(val)),
        Box::new(Expr::Number(Number::Rational(exp_rat))),
    );
}

fn negate_expr(expr: Expr, registry: &Registry) -> Result<Expr, EngineError> {
    match expr {
        Expr::Number(n) => Ok(Expr::Number(n.negate())),
        other => simplify(
            Expr::UnaryOp("MINUS".to_string(), Box::new(other)),
            registry,
        ),
    }
}

fn is_even_bigint(n: &BigInt) -> bool {
    n.sign == Sign::Zero || n.data.arms.first().map_or(true, |arm| arm % 2 == 0)
}

pub fn bigint_to_u32(n: &BigInt) -> Option<u32> {
    if n.sign == Sign::Negative || n.data.arms.len() > 1 {
        return None;
    }
    let val = *n.data.arms.first().unwrap_or(&0);
    u32::try_from(val).ok()
}

fn isolate_power_exponent(
    base: Expr,
    exponent: Expr,
    rhs: Expr,
    var: &str,
    registry: &Registry,
) -> Result<Vec<Expr>, EngineError> {
    let clean_base = simplify(base, registry)?;
    let clean_rhs = simplify(rhs, registry)?;

    if let (Expr::Number(base_num), Expr::Number(rhs_num)) = (&clean_base, &clean_rhs) {
        let base_rational = base_num.to_rational();
        let rhs_rational = rhs_num.to_rational();

        if base_rational.sign != Sign::Positive || rhs_rational.sign != Sign::Positive {
            return Ok(vec![]);
        }

        if base_rational.is_one() {
            return Ok(vec![]);
        }

        if let Some(exact_k) = exact_rational_log(&rhs_rational, &base_rational) {
            let k_expr = Expr::Number(exact_k.check_if_int());
            return isolate_variables(exponent, k_expr, var, registry);
        }
    }

    let ln_rhs = simplify(Expr::Function("ln".to_string(), vec![clean_rhs]), registry)?;
    let ln_base = simplify(Expr::Function("ln".to_string(), vec![clean_base]), registry)?;
    let new_rhs = Expr::BinaryOp("DIV".to_string(), Box::new(ln_rhs), Box::new(ln_base));
    return isolate_variables(exponent, new_rhs, var, registry);
}
