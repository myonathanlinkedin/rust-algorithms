use std::collections::{HashSet, VecDeque};

pub type Literal = i32; // positive = variable, negative = negated variable

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Clause {
    pub lits: Vec<Literal>,

}

impl Clause {
    pub fn new(mut lits: Vec<Literal>) -> Self {
        // Remove duplicate literals and sort for canonical form
        let mut set: HashSet<Literal> = HashSet::new();
        lits.retain(|l| set.insert(*l));
        lits.sort_unstable();
        Clause { lits }
    }

    // Checks if clause is a unit clause under current assignment
    pub fn is_unit(&self, assign: &Vec<Option<bool>>) -> Option<Literal> {
        let mut unassigned = None;
        for &l in &self.lits {
            let var = l.abs() as usize;
            match assign[var] {
                Some(val) => {
                    if (l > 0 && val) || (l < 0 && !val) {
                        return None; // clause already satisfied
                    }
                }
                None => {
                    if unassigned.is_some() {
                        return None; // more than one unassigned literal
                    }
                    unassigned = Some(l);
                }
            }
        }
        unassigned
    }

    // Returns true if clause is satisfied under assignment
    pub fn is_satisfied(&self, assign: &Vec<Option<bool>>) -> bool {
        self.lits.iter().any(|&l| {
            let var = l.abs() as usize;
            match assign[var] {
                Some(val) => (l > 0 && val) || (l < 0 && !val),
                None => false,
            }
        })
    }

    // Returns true if clause is falsified under assignment
    pub fn is_falsified(&self, assign: &Vec<Option<bool>>) -> bool {
        self.lits.iter().all(|&l| {
            let var = l.abs() as usize;
            match assign[var] {
                Some(val) => (l > 0 && !val) || (l < 0 && val),
                None => false,
            }
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CNF {
    pub clauses: Vec<Clause>,
    pub num_vars: usize,

}

impl CNF {
    pub fn new(clauses: Vec<Clause>, num_vars: usize) -> Self {
        CNF { clauses, num_vars }
    }

    // Generate Weak Pigeonhole Principle CNF:
    // pigeons > holes => unsatisfiable.
    // Variables x_{p,h} are encoded as (p * holes + h + 1)
    pub fn weak_pigeonhole(pigeons: usize, holes: usize) -> Self {
        assert!(holes > 0, "Number of holes must be positive");
        let num_vars = pigeons * holes;
        let mut clauses: Vec<Clause> = Vec::new();

        // Each pigeon must be in at least one hole
        for p in 0..pigeons {
            let mut lits = Vec::with_capacity(holes);
            for h in 0..holes {
                let var = (p * holes + h + 1) as i32;
                lits.push(var);
            }
            clauses.push(Clause::new(lits));
        }

        // No two pigeons share the same hole
        for h in 0..holes {
            for p1 in 0..pigeons {
                for p2 in (p1 + 1)..pigeons {
                    let v1 = (p1 * holes + h + 1) as i32;
                    let v2 = (p2 * holes + h + 1) as i32;
                    clauses.push(Clause::new(vec![-v1, -v2]));
                }
            }
        }

        CNF::new(clauses, num_vars)
    }
}

// ---------- Resolution utilities ----------
pub fn resolve(c1: &Clause, c2: &Clause, var: usize) -> Option<Clause> {
    let pos = var as i32;
    let neg = -(var as i32);
    if !(c1.lits.contains(&pos) && c2.lits.contains(&neg))
        && !(c1.lits.contains(&neg) && c2.lits.contains(&pos))
    {
        return None;
    }
    let mut new_lits = Vec::new();
    for &l in &c1.lits {
        if l.abs() as usize != var {
            new_lits.push(l);
        }
    }
    for &l in &c2.lits {
        if l.abs() as usize != var && !new_lits.contains(&l) {
            new_lits.push(l);
        }
    }
    // Tautology check: if both a literal and its negation appear, discard clause
    for &l in &new_lits {
        if new_lits.contains(&-l) {
            return None;
        }
    }
    Some(Clause::new(new_lits))
}

// ---------- DPLL SAT Solver ----------
pub fn dpll(cnf: &CNF) -> bool {
    let mut assign: Vec<Option<bool>> = vec![None; cnf.num_vars + 1];
    dpll_recursive(&cnf.clauses, &mut assign)
}

pub fn dpll_recursive(clauses: &Vec<Clause>, assign: &mut Vec<Option<bool>>) -> bool {
    // Unit propagation
    loop {
        let mut progress = false;
        for clause in clauses {
            if clause.is_satisfied(assign) {
                continue;
            }
            if let Some(unit_lit) = clause.is_unit(assign) {
                let var = unit_lit.abs() as usize;
                let val = unit_lit > 0;
                if let Some(existing) = assign[var] {
                    if existing != val {
                        return false; // conflict
                    }
                } else {
                    assign[var] = Some(val);
                    progress = true;
                }
            } else if clause.is_falsified(assign) {
                return false; // conflict
            }
        }
        if !progress {
            break;
        }
    }

    // Check if all clauses satisfied
    if clauses.iter().all(|c| c.is_satisfied(assign)) {
        return true;
    }

    // Choose unassigned variable (first found)
    let var = (1..assign.len())
        .find(|&i| assign[i].is_none())
        .expect("There must be an unassigned variable");

    // Branch true
    assign[var] = Some(true);
    if dpll_recursive(clauses, assign) {
        return true;
    }
    // Branch false
    assign[var] = Some(false);
    if dpll_recursive(clauses, assign) {
        return true;
    }

    // Backtrack
    assign[var] = None;
    false
}

// ---------- Simple resolution proof search (exponential) ----------
pub fn resolution_prove_unsat(cnf: &CNF) -> bool {
    // Breadth‑first search over clause space
    let mut known: HashSet<Clause> = cnf.clauses.iter().cloned().collect();
    let mut queue: VecDeque<(Clause, Clause)> = VecDeque::new();

    // Initialize queue with all pairs
    let clauses_vec: Vec<Clause> = known.iter().cloned().collect();
    for i in 0..clauses_vec.len() {
        for j in (i + 1)..clauses_vec.len() {
            queue.push_back((clauses_vec[i].clone(), clauses_vec[j].clone()));
        }
    }

    while let Some((c1, c2)) = queue.pop_front() {
        // Try to resolve on any variable appearing in both with opposite polarity
        let vars_c1: HashSet<usize> = c1.lits.iter().map(|l| l.abs() as usize).collect();
        let vars_c2: HashSet<usize> = c2.lits.iter().map(|l| l.abs() as usize).collect();
        let common: Vec<usize> = vars_c1.intersection(&vars_c2).cloned().collect();

        for var in common {
            if let Some(resolvent) = resolve(&c1, &c2, var) {
                if resolvent.lits.is_empty() {
                    // Empty clause derived => unsatisfiable
                    return true;
                }
                if known.insert(resolvent.clone()) {
                    // New clause, enqueue with all existing clauses
                    for existing in known.iter() {
                        if existing != &resolvent {
                            queue.push_back((resolvent.clone(), existing.clone()));
                        }
                    }
                }
            }
        }
    }
    false
}

// === END OF core.rs ===