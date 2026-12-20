use std::cell::RefCell;
use std::rc::{Rc, Weak};

#[derive(Debug)]
pub struct Officer {
    pub name: String,
    superior: RefCell<Weak<Officer>>,
    reports: RefCell<Vec<Rc<Officer>>>,
}

impl Officer {
    pub fn new(name: &str) -> Rc<Officer> {
        Rc::new(Officer {
            name: name.to_string(),
            superior: RefCell::new(Weak::new()),
            reports: RefCell::new(Vec::new()),
        })
    }

    // `Rc::clone` copies the pointer (count + 1), not the officer.
    // `Rc::downgrade` makes a Weak, which doesn't keep the superior alive.
    pub fn assign(superior: &Rc<Officer>, report: &Rc<Officer>) {
        superior.reports.borrow_mut().push(Rc::clone(report));
        *report.superior.borrow_mut() = Rc::downgrade(superior);
    }

    pub fn superior(&self) -> Option<Rc<Officer>> {
        self.superior.borrow().upgrade()
    }

    pub fn report_names(&self) -> Vec<String> {
        self.reports
            .borrow()
            .iter()
            .map(|r| r.name.clone())
            .collect()
    }

    // Walk up with `upgrade`. Each step holds a strong pointer only while
    // we look at it.
    pub fn chain_of_command(&self) -> Vec<String> {
        let mut names = vec![self.name.clone()];
        let mut current = self.superior();
        while let Some(officer) = current {
            names.push(officer.name.clone());
            current = officer.superior();
        }
        names
    }

    pub fn headcount(&self) -> usize {
        self.reports
            .borrow()
            .iter()
            .map(|r| 1 + r.headcount())
            .sum()
    }
}
