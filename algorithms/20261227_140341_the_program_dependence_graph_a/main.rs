mod types;
mod engine;

use types::{PDG, EdgeKind};

fn main() {
    // Example PDG
    let mut pdg = PDG::new();
    let entry = pdg.add_node("entry");
    let a = pdg.add_node("a");
    let b = pdg.add_node("b");
    let c = pdg.add_node("c");
    let d = pdg.add_node("d"); // unreachable

    pdg.add_edge(entry, a, EdgeKind::Control);
    pdg.add_edge(a, b, EdgeKind::Data);
    pdg.add_edge(b, c, EdgeKind::Control);
    pdg.add_edge(c, a, EdgeKind::Control); // cycle

    // Dead code elimination
    let optimized = engine::dead_code_elimination(&pdg, entry);

    // Assertions
    assert_eq!(optimized.nodes.len(), 4);
    assert!(!optimized.nodes.iter().any(|node| node.name == "d"));

    // Transitive closure
    let closure = engine::transitive_closure(&optimized);
    // entry can reach a,b,c
    assert!(closure[entry].contains(&a));
    assert!(closure[entry].contains(&b));
    assert!(closure[entry].contains(&c));
    // a can reach b,c,a
    assert!(closure[a].contains(&b));
    assert!(closure[a].contains(&c));
    assert!(closure[a].contains(&a));

    // Edge case tests
    test_empty_pdg();
    test_single_node();
    test_cycle();
    test_dead_code_elimination();
    test_transitive_closure();
}

fn test_empty_pdg() {
    let pdg = PDG::new();
    assert_eq!(pdg.nodes.len(), 0);
    assert_eq!(pdg.edges.len(), 0);
    let closure = engine::transitive_closure(&pdg);
    assert!(closure.is_empty());
}

fn test_single_node() {
    let mut pdg = PDG::new();
    let n0 = pdg.add_node("n0");
    assert_eq!(pdg.nodes.len(), 1);
    assert_eq!(pdg.edges.len(), 0);
    let closure = engine::transitive_closure(&pdg);
    assert_eq!(closure.len(), 1);
    assert!(closure[0].contains(&0));
}

fn test_cycle() {
    let mut pdg = PDG::new();
    let n0 = pdg.add_node("n0");
    let n1 = pdg.add_node("n1");
    let n2 = pdg.add_node("n2");
    pdg.add_edge(n0, n1, EdgeKind::Control);
    pdg.add_edge(n1, n2, EdgeKind::Control);
    pdg.add_edge(n2, n0, EdgeKind::Control);
    let closure = engine::transitive_closure(&pdg);
    for i in 0..3 {
        assert_eq!(closure[i].len(), 3);
        assert!(closure[i].contains(&0));
        assert!(closure[i].contains(&1));
        assert!(closure[i].contains(&2));
    }
}

fn test_dead_code_elimination() {
    let mut pdg = PDG::new();
    let entry = pdg.add_node("entry");
    let a = pdg.add_node("a");
    let b = pdg.add_node("b");
    let c = pdg.add_node("c");
    let d = pdg.add_node("d"); // unreachable
    pdg.add_edge(entry, a, EdgeKind::Control);
    pdg.add_edge(a, b, EdgeKind::Data);
    pdg.add_edge(b, c, EdgeKind::Control);
    let optimized = engine::dead_code_elimination(&pdg, entry);
    assert_eq!(optimized.nodes.len(), 4);
    assert!(!optimized.nodes.iter().any(|node| node.name == "d"));
}

fn test_transitive_closure() {
    let mut pdg = PDG::new();
    let n0 = pdg.add_node("n0");
    let n1 = pdg.add_node("n1");
    let n2 = pdg.add_node("n2");
    pdg.add_edge(n0, n1, EdgeKind::Control);
    pdg.add_edge(n1, n2, EdgeKind::Control);
    let closure = engine::transitive_closure(&pdg);
    assert_eq!(closure[0], vec![0, 1, 2]);
    assert_eq!(closure[1], vec![1, 2]);
    assert_eq!(closure[2], vec![2]);
}