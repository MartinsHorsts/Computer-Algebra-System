use crate::EngineOutput;
use crate::big_num::types::*;
use crate::main_engine::types::*;
use crate::parser::driver::*;
use crate::parser::types::MathConstant;
use crate::render::types::*;

const PREC_NONE: u8 = 0;
const PREC_EQUATION: u8 = 10;
const PREC_ADD: u8 = 20;
const PREC_MUL: u8 = 30;
const PREC_UNARY: u8 = 40;
const PREC_POW: u8 = 50;
const PREC_ATOM: u8 = 70;

/// Converts solver/simplifier output into a read-only DisplayNode tree.
pub fn lower_engine_output(output: &EngineOutput) -> DisplayNode {
    match output {
        EngineOutput::Simplified(expr) => lower_expr(expr, PREC_NONE),
        EngineOutput::Solutions { var, roots } => {
            if roots.is_empty() {
                return status_text("No real solutions");
            }

            // Iterate over all roots and add to row with commas and spacing
            let mut row = Vec::new();
            for (idx, root) in roots.iter().enumerate() {
                if idx > 0 {
                    row.push(DisplayNode::Symbol {
                        text: ",".to_string(),
                        kind: AtomKind::Punct,
                        variant: FontVariant::Roman,
                    });
                    // 1.0 em seperation between each distinct solution
                    row.push(DisplayNode::Space { em: 1000 });
                }

                append_to_row(&mut row, lower_variable(var));
                row.push(rel_symbol("="));
                append_to_row(&mut row, lower_expr(root, PREC_EQUATION));
            }

            return make_row(row);
        }
        EngineOutput::Identity => status_text("All real numbers (Identity)"),
        EngineOutput::NoSolution => status_text("No real solutions"),
        EngineOutput::IdentityWithExclusions { var, excluded } => {
            let mut row = vec![
                DisplayNode::Symbol {
                    text: "All real ".to_string(),
                    kind: AtomKind::Ord,
                    variant: FontVariant::Roman,
                },
                lower_expr(&Expr::Variable(var.clone()), 0),
                DisplayNode::Symbol {
                    text: ",".to_string(),
                    kind: AtomKind::Punct,
                    variant: FontVariant::Roman,
                },
                DisplayNode::Space { em: 350 },
            ];

            for (idx, excl) in excluded.iter().enumerate() {
                if idx > 0 {
                    row.push(DisplayNode::Symbol {
                        text: ",".to_string(),
                        kind: AtomKind::Punct,
                        variant: FontVariant::Roman,
                    });
                    row.push(DisplayNode::Space { em: 300 });
                }
                row.push(lower_expr(&Expr::Variable(var.clone()), 0));
                row.push(DisplayNode::Symbol {
                    text: "≠".to_string(),
                    kind: AtomKind::Rel,
                    variant: FontVariant::Roman,
                });
                row.push(lower_expr(excl, 0));
            }

            DisplayNode::Row(row)
        }
        EngineOutput::PeriodicSolutions { var, families } => {
            let mut row = Vec::new();
            for (idx, fam) in families.iter().enumerate() {
                if idx > 0 {
                    row.push(DisplayNode::Symbol {
                        text: ",".to_string(),
                        kind: AtomKind::Punct,
                        variant: FontVariant::Roman,
                    });
                    row.push(DisplayNode::Space { em: 450 });
                }
                row.push(lower_expr(&Expr::Variable(var.clone()), 0));
                row.push(DisplayNode::Symbol {
                    text: "=".to_string(),
                    kind: AtomKind::Rel,
                    variant: FontVariant::Roman,
                });
                row.push(lower_expr(&fam.base, 0));
                row.push(DisplayNode::Symbol {
                    text: "+".to_string(),
                    kind: AtomKind::Bin,
                    variant: FontVariant::Roman,
                });
                row.push(lower_expr(&fam.period, 20));
                row.push(lower_expr(&Expr::Variable(fam.param.clone()), 0));
            }

            if let Some(first) = families.first() {
                row.push(DisplayNode::Space { em: 450 });
                row.push(DisplayNode::Symbol {
                    text: format!("({} ∈ ℤ)", first.param),
                    kind: AtomKind::Ord,
                    variant: FontVariant::Roman,
                });
            }

            DisplayNode::Row(row)
        }
        EngineOutput::Interval { var, intervals } => {
            let mut row = vec![
                lower_expr(&Expr::Variable(var.clone()), 0),
                DisplayNode::Symbol {
                    text: "∈".to_string(),
                    kind: AtomKind::Bin,
                    variant: FontVariant::Roman,
                },
            ];

            for (idx, interval) in intervals.iter().enumerate() {
                if idx > 0 {
                    row.push(DisplayNode::Symbol {
                        text: "∪".to_string(),
                        kind: AtomKind::Bin,
                        variant: FontVariant::Roman,
                    });
                }
                row.push(lower_interval_node(interval));
            }

            return DisplayNode::Row(row);
        }
        EngineOutput::Unsupported { reason } => DisplayNode::Symbol {
            text: format!("Unsupported: {}", reason),
            kind: AtomKind::Ord,
            variant: FontVariant::Roman,
        },
    }
}

/// Converts an Expr subtree into a DisplayNode, inserting Delimited parens when prec < parent_prec.
pub fn lower_expr(expr: &Expr, parent_prec: u8) -> DisplayNode {
    match expr {
        Expr::Equation(lhs, rhs) => {
            // Never parenthesize equation
            // At most one equation node so no lower precedence possible
            let mut row = Vec::new();
            append_to_row(&mut row, lower_expr(lhs, PREC_EQUATION));
            row.push(rel_symbol("="));
            append_to_row(&mut row, lower_expr(rhs, PREC_EQUATION));
            return maybe_wrap(make_row(row), PREC_EQUATION, parent_prec);
        }
        Expr::Number(number) => lower_number(number, parent_prec),
        Expr::Variable(name) => lower_variable(name),
        Expr::Function(name, exprs) => lower_function(name, exprs, parent_prec),
        Expr::BinaryOp(op, lhs, rhs) => match op.as_str() {
            "PLUS" => {
                let mut row = Vec::new();
                append_to_row(&mut row, lower_expr(lhs, PREC_ADD));

                // Check if we should rewrite a + (-b) as a - b
                if let Some(pos_rhs) = extract_negated_expr(rhs) {
                    row.push(bin_symbol("-"));
                    append_to_row(&mut row, lower_expr(&pos_rhs, PREC_ADD + 1));
                } else {
                    row.push(bin_symbol("+"));
                    append_to_row(&mut row, lower_expr(rhs, PREC_ADD));
                };

                return maybe_wrap(make_row(row), PREC_ADD, parent_prec);
            }
            "MINUS" => {
                let mut row = Vec::new();
                append_to_row(&mut row, lower_expr(lhs, PREC_ADD));
                row.push(bin_symbol("-"));

                let rhs_node = if extract_negated_expr(rhs).is_some() {
                    wrap_parents(lower_expr(rhs, PREC_NONE))
                } else {
                    lower_expr(rhs, PREC_ADD + 1)
                };
                append_to_row(&mut row, rhs_node);

                return maybe_wrap(make_row(row), PREC_ADD, parent_prec);
            }
            "MULT" => {
                let lhs_node = lower_expr(lhs, PREC_MUL);

                let rhs_node = if extract_negated_expr(rhs).is_some() {
                    wrap_parents(lower_expr(rhs, PREC_NONE))
                } else {
                    lower_expr(rhs, PREC_MUL)
                };

                let mut row = Vec::new();
                let explicit_dot = needs_explicit_mul_dot(lhs, &rhs_node);
                append_to_row(&mut row, lhs_node);
                if explicit_dot {
                    row.push(bin_symbol("·"));
                }
                append_to_row(&mut row, rhs_node);

                return maybe_wrap(make_row(row), PREC_MUL, parent_prec);
            }
            "DIV" => {
                let frac = DisplayNode::Fraction {
                    numerator: Box::new(lower_expr(lhs, PREC_NONE)),
                    denominator: Box::new(lower_expr(rhs, PREC_NONE)),
                };
                return maybe_wrap(frac, PREC_ATOM, parent_prec);
            }

            "EXP" => lower_power(lhs, rhs, parent_prec),

            _ => {
                let mut row = Vec::new();
                append_to_row(&mut row, lower_expr(lhs, PREC_NONE));
                row.push(bin_symbol(op));
                append_to_row(&mut row, lower_expr(rhs, PREC_NONE));
                return make_row(row);
            }
        },
        Expr::UnaryOp(op, inner) => match op.as_str() {
            "PLUS" => lower_expr(inner, parent_prec),
            "MINUS" => {
                let inner_node = if extract_negated_expr(inner).is_some() {
                    wrap_parents(lower_expr(inner, PREC_NONE))
                } else {
                    lower_expr(inner, PREC_MUL)
                };

                let mut row = vec![prefix_minus_symbol()];
                append_to_row(&mut row, inner_node);
                return maybe_wrap(make_row(row), PREC_UNARY, parent_prec);
            }
            _ => lower_expr(inner, parent_prec),
        },
        Expr::Constant(c) => lower_constant(c),
    }
}

/// Inspects EXP / pow(base, exp) to decide between Radical (sqrt / nth-root) and Scripts (superscript).
fn lower_power(base: &Expr, exp: &Expr, parent_prec: u8) -> DisplayNode {
    if let Some((p, q)) = extract_positive_root_exponent(exp) {
        let radicand_node = if is_one_bigint(&p) {
            lower_expr(base, PREC_NONE)
        } else {
            let powered_base = Expr::BinaryOp(
                "EXP".to_string(),
                Box::new(base.clone()),
                Box::new(Expr::Number(Number::Int(p))),
            );

            lower_expr(&powered_base, PREC_NONE)
        };

        let index = if is_two_bigint(&q) {
            None
        } else {
            Some(Box::new(lower_unsigned_bigint(&q)))
        };

        let radical = DisplayNode::Radical {
            index,
            radicand: Box::new(radicand_node),
        };

        return maybe_wrap(radical, PREC_ATOM, parent_prec);
    }

    let base_node = if needs_base_power_parens(base) {
        wrap_parents(lower_expr(base, PREC_NONE))
    } else {
        lower_expr(base, PREC_POW)
    };

    let sup_node = lower_expr(exp, PREC_NONE);
    let scripts = DisplayNode::Scripts {
        base: Box::new(base_node),
        sup: Some(Box::new(sup_node)),
        sub: None,
    };

    return maybe_wrap(scripts, PREC_POW, parent_prec);
}

/// Lowers registered functions (pow, ln, log, log2, logk, and generic f(a, b)).
fn lower_function(name: &str, args: &[Expr], parent_prec: u8) -> DisplayNode {
    let lower_name = name.to_ascii_lowercase();

    match (lower_name.as_str(), args.len()) {
        ("pow", 2) => lower_power(&args[0], &args[1], parent_prec),

        ("log2", 1) => {
            let log_sub_2 = DisplayNode::Scripts {
                base: Box::new(op_symbol("log")),
                sup: None,
                sub: Some(Box::new(roman_ord_symbol("2"))),
            };
            let arg_parens = wrap_parents(lower_expr(&args[0], PREC_NONE));
            return maybe_wrap(
                make_row(vec![log_sub_2, arg_parens]),
                PREC_ATOM,
                parent_prec,
            );
        }

        ("logk", 2) => {
            let log_sub_k = DisplayNode::Scripts {
                base: Box::new(op_symbol("log")),
                sup: None,
                sub: Some(Box::new(lower_expr(&args[0], PREC_NONE))),
            };

            let arg_parens = wrap_parents(lower_expr(&args[1], PREC_NONE));
            return maybe_wrap(
                make_row(vec![log_sub_k, arg_parens]),
                PREC_ATOM,
                parent_prec,
            );
        }

        _ => {
            let mut arg_row = Vec::new();
            for (i, arg) in args.iter().enumerate() {
                if i > 0 {
                    arg_row.push(DisplayNode::Symbol {
                        text: ",".to_string(),
                        kind: AtomKind::Punct,
                        variant: FontVariant::Roman,
                    });
                }
                append_to_row(&mut arg_row, lower_expr(arg, PREC_NONE));
            }

            let call = make_row(vec![
                op_symbol(&lower_name),
                wrap_parents(make_row(arg_row)),
            ]);
            return maybe_wrap(call, PREC_ATOM, parent_prec);
        }
    }
}

fn lower_number(num: &Number, parent_prec: u8) -> DisplayNode {
    match num {
        Number::Int(n) => {
            if is_zero_bigint(n) {
                return roman_ord_symbol("0");
            }

            let mag = lower_unsigned_bigint(n);
            if n.sign == Sign::Negative {
                let neg = DisplayNode::Row(vec![prefix_minus_symbol(), mag]);
                return maybe_wrap(neg, PREC_UNARY, parent_prec);
            } else {
                return mag;
            }
        }
        Number::Rational(r) => {
            if r.sign == Sign::Zero || is_zero_bigint(&r.numerator) {
                return roman_ord_symbol("0");
            }

            if is_one_bigint(&r.denominator) {
                let mag = lower_unsigned_bigint(&r.numerator);
                return if r.sign == Sign::Negative {
                    let neg = DisplayNode::Row(vec![prefix_minus_symbol(), mag]);
                    maybe_wrap(neg, PREC_UNARY, parent_prec)
                } else {
                    mag
                };
            }

            let frac = DisplayNode::Fraction {
                numerator: Box::new(lower_unsigned_bigint(&r.numerator)),
                denominator: Box::new(lower_unsigned_bigint(&r.denominator)),
            };

            if r.sign == Sign::Negative {
                let neg_frac = DisplayNode::Row(vec![prefix_minus_symbol(), frac]);
                return maybe_wrap(neg_frac, PREC_UNARY, parent_prec);
            } else {
                return maybe_wrap(frac, PREC_ATOM, parent_prec);
            }
        }
    }
}

fn lower_variable(name: &str) -> DisplayNode {
    let text = match name {
        "pi" | "PI" => "π".to_string(),
        "theta" => "θ".to_string(),
        "alpha" => "α".to_string(),
        "beta" => "β".to_string(),
        "gamma" => "γ".to_string(),
        "delta" => "δ".to_string(),
        _ => to_math_italic(name),
    };

    return DisplayNode::Symbol {
        text,
        kind: AtomKind::Ord,
        variant: FontVariant::Italic,
    };
}

fn lower_constant(constant: &MathConstant) -> DisplayNode {
    let text = match constant {
        MathConstant::Pi => "π".to_string(),
        MathConstant::E => "e".to_string(),
        MathConstant::I => "i".to_string(),
    };

    return DisplayNode::Symbol {
        text,
        kind: AtomKind::Ord,
        variant: FontVariant::Italic,
    };
}

/// Maps ASCII single-letter variables ('a'..='z', 'A'..='Z') to Unicode Mathematical Italic chars.
pub fn to_math_italic(var_name: &str) -> String {
    var_name
        .chars()
        .map(|ch| match ch {
            'A'..='Z' => char::from_u32(0x1D434 + (ch as u32 - 'A' as u32)).unwrap_or(ch),
            'h' => '\u{210E}', // U+1D455 reserved for planks constant - Italic H at U+210E
            'a'..='z' => char::from_u32(0x1D44E + (ch as u32 - 'a' as u32)).unwrap_or(ch),
            _ => ch,
        })
        .collect()
}

/// Returns true if a right-hand multiplication factor begins with digits and needs an explicit '·'.
fn starts_with_numeral(node: &DisplayNode) -> bool {
    match node {
        DisplayNode::Symbol { text, .. } => text.chars().next().is_some_and(|c| c.is_ascii_digit()),
        DisplayNode::Row(items) => items.first().is_some_and(starts_with_numeral),
        DisplayNode::Scripts { base, .. } => starts_with_numeral(base),
        DisplayNode::Fraction { .. }
        | DisplayNode::Radical { .. }
        | DisplayNode::Delimited { .. }
        | DisplayNode::Space { .. } => false,
    }
}

fn needs_explicit_mul_dot(lhs: &Expr, rhs_node: &DisplayNode) -> bool {
    if starts_with_numeral(rhs_node) {
        return true;
    }

    if matches!(rhs_node, DisplayNode::Fraction { .. }) {
        return true;
    }

    if let Expr::Variable(lhs_name) = lhs {
        if lhs_name.len() > 1 && lhs_name.eq_ignore_ascii_case("pi") {
            return true;
        }
    }

    return false;
}

fn needs_base_power_parens(base: &Expr) -> bool {
    match base {
        Expr::BinaryOp(..) | Expr::UnaryOp(..) | Expr::Equation(..) | Expr::Function(..) => true,
        Expr::Number(Number::Int(n)) => n.sign == Sign::Negative && !is_zero_bigint(n),
        Expr::Number(Number::Rational(r)) => {
            (r.sign == Sign::Negative && !is_zero_bigint(&r.numerator))
                || !is_one_bigint(&r.denominator)
        }
        Expr::Variable(_) => false,
        Expr::Constant(_) => false,
    }
}

fn extract_positive_root_exponent(exp: &Expr) -> Option<(BigInt, BigInt)> {
    match exp {
        Expr::Number(Number::Rational(r)) => {
            if r.sign == Sign::Positive
                && !is_zero_bigint(&r.numerator)
                && !is_zero_bigint(&r.denominator)
                && !is_one_bigint(&r.denominator)
            {
                Some((r.numerator.clone(), r.denominator.clone()))
            } else {
                None
            }
        }

        Expr::BinaryOp(op, num, den) if op == "DIV" => {
            if let (Expr::Number(Number::Int(p)), Expr::Number(Number::Int(q))) =
                (num.as_ref(), den.as_ref())
            {
                if p.sign == Sign::Positive
                    && q.sign == Sign::Positive
                    && !is_zero_bigint(p)
                    && !is_zero_bigint(q)
                    && !is_one_bigint(q)
                {
                    return Some((p.clone(), q.clone()));
                }
            }
            None
        }

        _ => None,
    }
}

fn extract_negated_expr(expr: &Expr) -> Option<Expr> {
    match expr {
        Expr::UnaryOp(op, inner) if op == "MINUS" => Some((**inner).clone()),

        Expr::Number(Number::Rational(r))
            if r.sign == Sign::Negative && !is_zero_bigint(&r.numerator) =>
        {
            Some(Expr::Number(Number::Rational(BigRational {
                sign: Sign::Positive,
                numerator: r.numerator.clone(),
                denominator: r.denominator.clone(),
            })))
        }

        Expr::BinaryOp(op, lhs, rhs) if op == "MULT" || op == "DIV" => {
            let pos_lhs = extract_negated_expr(lhs)?;
            Some(Expr::BinaryOp(op.clone(), Box::new(pos_lhs), rhs.clone()))
        }
        _ => None,
    }
}

fn lower_unsigned_bigint(n: &BigInt) -> DisplayNode {
    if is_zero_bigint(n) {
        return roman_ord_symbol("0");
    }
    let pos = BigInt {
        sign: Sign::Positive,
        data: n.data.clone(),
    };
    roman_ord_symbol(&pos.to_string())
}

fn lower_interval_node(interval: &Interval) -> DisplayNode {
    let mut parts = Vec::with_capacity(5);

    match &interval.lower {
        Bound::NegInfinity => {
            parts.push(DisplayNode::Symbol {
                text: "(-∞".to_string(),
                kind: AtomKind::Ord,
                variant: FontVariant::Roman,
            });
        }
        Bound::PosInfinity => {
            parts.push(DisplayNode::Symbol {
                text: "(∞".to_string(),
                kind: AtomKind::Ord,
                variant: FontVariant::Roman,
            });
        }
        Bound::Open(e) => {
            parts.push(DisplayNode::Symbol {
                text: "(".to_string(),
                kind: AtomKind::Ord,
                variant: FontVariant::Roman,
            });
            parts.push(lower_expr(e, 0));
        }
        Bound::Closed(e) => {
            parts.push(DisplayNode::Symbol {
                text: "[".to_string(),
                kind: AtomKind::Ord,
                variant: FontVariant::Roman,
            });
            parts.push(lower_expr(e, 0));
        }
    }

    parts.push(DisplayNode::Symbol {
        text: ",".to_string(),
        kind: AtomKind::Punct,
        variant: FontVariant::Roman,
    });
    parts.push(DisplayNode::Space { em: 200 });

    match &interval.upper {
        Bound::NegInfinity => {
            parts.push(DisplayNode::Symbol {
                text: "-∞)".to_string(),
                kind: AtomKind::Ord,
                variant: FontVariant::Roman,
            });
        }
        Bound::PosInfinity => {
            parts.push(DisplayNode::Symbol {
                text: "∞)".to_string(),
                kind: AtomKind::Ord,
                variant: FontVariant::Roman,
            });
        }
        Bound::Open(e) => {
            parts.push(lower_expr(e, 0));
            parts.push(DisplayNode::Symbol {
                text: ")".to_string(),
                kind: AtomKind::Ord,
                variant: FontVariant::Roman,
            });
        }
        Bound::Closed(e) => {
            parts.push(lower_expr(e, 0));
            parts.push(DisplayNode::Symbol {
                text: "]".to_string(),
                kind: AtomKind::Ord,
                variant: FontVariant::Roman,
            });
        }
    }

    return DisplayNode::Row(parts);
}

fn is_zero_bigint(n: &BigInt) -> bool {
    n.sign == Sign::Zero
        || n.data.arms.is_empty()
        || (n.data.arms.len() == 1 && n.data.arms[0] == 0)
}

fn is_one_bigint(n: &BigInt) -> bool {
    n.sign == Sign::Positive && n.data.arms.len() == 1 && n.data.arms[0] == 1
}

fn is_two_bigint(n: &BigInt) -> bool {
    n.sign == Sign::Positive && n.data.arms.len() == 1 && n.data.arms[0] == 2
}

fn maybe_wrap(node: DisplayNode, child_prec: u8, parent_prec: u8) -> DisplayNode {
    if child_prec < parent_prec {
        wrap_parents(node)
    } else {
        node
    }
}

fn wrap_parents(inner: DisplayNode) -> DisplayNode {
    DisplayNode::Delimited {
        open: '(',
        close: ')',
        inner: Box::new(inner),
    }
}

fn append_to_row(row: &mut Vec<DisplayNode>, node: DisplayNode) {
    match node {
        DisplayNode::Row(children) => row.extend(children),
        other => row.push(other),
    }
}

fn make_row(mut items: Vec<DisplayNode>) -> DisplayNode {
    if items.len() == 1 {
        items.pop().unwrap()
    } else {
        DisplayNode::Row(items)
    }
}

fn roman_ord_symbol(text: &str) -> DisplayNode {
    DisplayNode::Symbol {
        text: text.to_string(),
        kind: AtomKind::Ord,
        variant: FontVariant::Roman,
    }
}

/// Prefix unary minus uses AtomKind::Ord so "-3" has no gap between "-" and "3"
fn prefix_minus_symbol() -> DisplayNode {
    roman_ord_symbol("-")
}

fn bin_symbol(text: &str) -> DisplayNode {
    DisplayNode::Symbol {
        text: text.to_string(),
        kind: AtomKind::Bin,
        variant: FontVariant::Roman,
    }
}

fn rel_symbol(text: &str) -> DisplayNode {
    DisplayNode::Symbol {
        text: text.to_string(),
        kind: AtomKind::Op,
        variant: FontVariant::Roman,
    }
}

fn op_symbol(text: &str) -> DisplayNode {
    DisplayNode::Symbol {
        text: text.to_string(),
        kind: AtomKind::Op,
        variant: FontVariant::Roman,
    }
}

fn status_text(msg: &str) -> DisplayNode {
    roman_ord_symbol(msg)
}
