mod core;
use core::{Clause, CNF, dpll, resolution_prove_unsat};

fn main() {
    // Simple sanity checks executed at runtime
    let cnf_sat = CNF::weak_pigeonhole(2, 2); // 2 pigeons, 2 holes => satisfiable
    assert!(dpll(&cnf_sat));
    assert!(!resolution_prove_unsat(&cnf_sat)); // resolution should not find empty clause

    let cnf_unsat = CNF::weak_pigeonhole(3, 2); // 3 pigeons, 2 holes => unsatisfiable
    assert!(!dpll(&cnf_unsat));
    assert!(resolution_prove_unsat(&cnf_unsat));
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::{Clause, CNF, resolve};

    #[test]
    fn test_wphp_structure() {
        let pigeons = 3;
        let holes = 2;
        let cnf = CNF::weak_pigeonhole(pigeons, holes);
        assert_eq!(cnf.num_vars, pigeons * holes);
        // Expected clauses: pigeons (3) + C(pigeons,2)*holes = 3 + 3*2 = 9
        assert_eq!(cnf.clauses.len(), 9);
    }

    #[test]
    fn test_resolution_step() {
        // (x1 ∨ x2) and (¬x1 ∨ x3) resolve on x1 => (x2 ∨ x3)
        let c1 = Clause::new(vec![1, 2]);
        let c2 = Clause::new(vec![-1, 3]);
        let res = resolve(&c1, &c2, 1).expect("Resolution should succeed");
        let expected = Clause::new(vec![2, 3]);
        assert_eq!(res, expected);
    }

    #[test]
    fn test_dpll_sat() {
        // Simple satisfiable CNF: (x1) ∧ (¬x1 ∨ x2)
        let c1 = Clause::new(vec![1]);
        let c2 = Clause::new(vec![-1, 2]);
        let cnf = CNF::new(vec![c1, c2], 2);
        assert!(dpll(&cnf));
    }

    #[test]
    fn test_dpll_unsat() {
        // Simple unsatisfiable CNF: (x1) ∧ (¬x1)
        let c1 = Clause::new(vec![1]);
        let c2 = Clause::new(vec![-1]);
        let cnf = CNF::new(vec![c1, c2], 1);
        assert!(!dpll(&cnf));
    }

    #[test]
    fn test_resolution_prove_unsat_small() {
        // Unsat instance from above
        let c1 = Clause::new(vec![1]);
        let c2 = Clause::new(vec![-1]);
        let cnf = CNF::new(vec![c1, c2], 1);
        assert!(resolution_prove_unsat(&cnf));
    }

    #[test]
    fn test_resolution_prove_unsat_wphp() {
        // 3 pigeons, 2 holes is unsat; resolution should eventually find empty clause
        let cnf = CNF::weak_pigeonhole(3, 2);
        assert!(resolution_prove_unsat(&cnf));
    }

    #[test]
    fn test_resolution_prove_sat_wphp() {
        // 2 pigeons, 2 holes is sat; resolution must not derive empty clause
        let cnf = CNF::weak_pigeonhole(2, 2);
        assert!(!resolution_prove_unsat(&cnf));
    }
}

// === END OF main.rs ===