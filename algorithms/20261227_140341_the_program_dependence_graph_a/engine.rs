use crate::types::{PDG, EdgeKind};

pub fn transitive_closure(pdg: &PDG) -> Vec<Vec<usize>> {
    let n = pdg.nodes.len();
    let adj = pdg.adjacency_list();
    let mut reach = vec![vec![false; n]; n];
    for i in 0..n {
        dfs(i, i, &adj, &mut reach);
    }
    let mut result = vec![Vec::new(); n];
    for i in 0..n {
        for j in 0..n {
            if reach[i][j] {
                result[i].push(j);
            }
        }
    }
    result
}

pub fn dfs(start: usize, current: usize, adj: &Vec<Vec<usize>>, reach: &mut Vec<Vec<bool>>) {
    if reach[start][current] {
        return;
    }
    reach[start][current] = true;
    for &next in &adj[current] {
        dfs(start, next, adj, reach);
    }
}

pub fn dead_code_elimination(pdg: &PDG, entry: usize) -> PDG {
    let n = pdg.nodes.len();
    let reach = transitive_closure(pdg);
    let mut reachable = vec![false; n];
    for &node in &reach[entry] {
        reachable[node] = true;
    }
    reachable[entry] = true;
    let mut new_pdg = PDG::new();
    let mut old_to_new = vec![None; n];
    for (old_id, node) in pdg.nodes.iter().enumerate() {
        if reachable[old_id] {
            let new_id = new_pdg.add_node(&node.name);
            old_to_new[old_id] = Some(new_id);
        }
    }
    for edge in &pdg.edges {
        if let (Some(new_from), Some(new_to)) = (old_to_new[edge.from], old_to_new[edge.to]) {
            new_pdg.add_edge(new_from, new_to, edge.kind.clone());
        }
    }
    new_pdg
}