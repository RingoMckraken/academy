#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Inputs {
    pub base: f64,
    pub stock: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Formula {
    Const(f64),
    Base,
    Stock,
    Add(Box<Formula>, Box<Formula>),
    Mul(Box<Formula>, Box<Formula>),
    Min(Box<Formula>, Box<Formula>),
}

impl Formula {
    pub fn plus(a: Formula, b: Formula) -> Formula {
        Formula::Add(Box::new(a), Box::new(b))
    }

    pub fn times(a: Formula, b: Formula) -> Formula {
        Formula::Mul(Box::new(a), Box::new(b))
    }

    pub fn min(a: Formula, b: Formula) -> Formula {
        Formula::Min(Box::new(a), Box::new(b))
    }

    // `a` is `&Box<Formula>`; method calls auto-deref through the box.
    pub fn eval(&self, inputs: Inputs) -> f64 {
        match self {
            Formula::Const(c) => *c,
            Formula::Base => inputs.base,
            Formula::Stock => inputs.stock,
            Formula::Add(a, b) => a.eval(inputs) + b.eval(inputs),
            Formula::Mul(a, b) => a.eval(inputs) * b.eval(inputs),
            Formula::Min(a, b) => a.eval(inputs).min(b.eval(inputs)),
        }
    }

    pub fn size(&self) -> usize {
        match self {
            Formula::Const(_) | Formula::Base | Formula::Stock => 1,
            Formula::Add(a, b) | Formula::Mul(a, b) | Formula::Min(a, b) => 1 + a.size() + b.size(),
        }
    }

    // Simplify the children first (bottom-up), then look at the pair. The
    // match takes `self` by value, so `a` and `b` are owned boxes we can
    // move out of with `*`.
    pub fn simplify(self) -> Formula {
        use Formula::*;
        match self {
            Add(a, b) => match (a.simplify(), b.simplify()) {
                (Const(x), Const(y)) => Const(x + y),
                (x, Const(z)) | (Const(z), x) if z == 0.0 => x,
                (x, y) => Formula::plus(x, y),
            },
            Mul(a, b) => match (a.simplify(), b.simplify()) {
                (Const(x), Const(y)) => Const(x * y),
                (x, Const(one)) | (Const(one), x) if one == 1.0 => x,
                (x, y) => Formula::times(x, y),
            },
            Min(a, b) => match (a.simplify(), b.simplify()) {
                (Const(x), Const(y)) => Const(x.min(y)),
                (x, y) => Formula::min(x, y),
            },
            leaf => leaf,
        }
    }
}

impl std::fmt::Display for Formula {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Formula::Const(c) => write!(f, "{c}"),
            Formula::Base => write!(f, "base"),
            Formula::Stock => write!(f, "stock"),
            Formula::Add(a, b) => write!(f, "({a} + {b})"),
            Formula::Mul(a, b) => write!(f, "({a} * {b})"),
            Formula::Min(a, b) => write!(f, "min({a}, {b})"),
        }
    }
}
