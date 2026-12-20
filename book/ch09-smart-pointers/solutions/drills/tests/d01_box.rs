// Copy of book/ch09-smart-pointers/drills/tests/d01_box.rs, run against the solution crate.
use ch09_drills_solution::d01_box::*;

fn c(x: f64) -> Formula {
    Formula::Const(x)
}

const INPUTS: Inputs = Inputs {
    base: 10.0,
    stock: 4.0,
};

#[test]
fn eval_follows_the_tree() {
    let f = Formula::plus(Formula::times(Formula::Base, c(2.0)), Formula::Stock);
    assert_eq!(f.eval(INPUTS), 24.0);
    assert_eq!(
        Formula::min(Formula::Base, Formula::Stock).eval(INPUTS),
        4.0
    );
    assert_eq!(c(3.5).eval(INPUTS), 3.5);
}

#[test]
fn size_counts_nodes() {
    let f = Formula::plus(Formula::times(Formula::Base, c(2.0)), Formula::Stock);
    assert_eq!(f.size(), 5);
    assert_eq!(Formula::Base.size(), 1);
}

#[test]
fn display_is_fully_parenthesised() {
    let f = Formula::plus(Formula::times(Formula::Base, c(2.0)), Formula::Stock);
    assert_eq!(f.to_string(), "((base * 2) + stock)");
    assert_eq!(
        Formula::min(c(0.5), Formula::Stock).to_string(),
        "min(0.5, stock)"
    );
}

#[test]
fn simplify_folds_constants() {
    let f = Formula::plus(Formula::times(c(2.0), c(3.0)), c(4.0));
    assert_eq!(f.simplify(), c(10.0));
    assert_eq!(Formula::min(c(2.0), c(3.0)).simplify(), c(2.0));
}

#[test]
fn simplify_removes_identities() {
    let f = Formula::times(Formula::plus(Formula::Base, c(0.0)), c(1.0));
    assert_eq!(f.simplify(), Formula::Base);
    let g = Formula::plus(c(0.0), Formula::times(c(1.0), Formula::Stock));
    assert_eq!(g.simplify(), Formula::Stock);
}

#[test]
fn simplify_keeps_what_it_cant_fold() {
    let f = Formula::plus(Formula::Base, Formula::times(c(2.0), c(2.0)));
    let simple = f.simplify();
    assert_eq!(simple, Formula::plus(Formula::Base, c(4.0)));
    assert_eq!(simple.eval(INPUTS), 14.0);
}
