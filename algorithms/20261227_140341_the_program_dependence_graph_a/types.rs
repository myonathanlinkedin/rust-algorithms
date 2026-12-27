use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum EdgeKind {
    Control,
    Data,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub id: usize,
    pub name: String,

}

#[derive(Debug, Clone, PartialEq)]
pub struct Edge {
    pub from: usize,
    pub to: usize,
    pub kind: EdgeKind,

}

#[derive(Debug, Clone, PartialEq)]
pub struct PDG {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,

}

impl PDG {
    pub fn new() -> Self {
        PDG {
            nodes: Vec::new(),
            edges: Vec::new(),
        }
    }

    pub fn add_node(&mut self, name: &str) -> usize {
        let id = self.nodes.len();
        self.nodes.push(Node {
            id,
            name: name.to_string(),
        });
        id
    }

    pub fn add_edge(&mut self, from: usize, to: usize, kind: EdgeKind) {
        self.edges.push(Edge { from, to, kind });
    }

    pub fn get_node(&self, id: usize) -> Option<&Node> {
        self.nodes.get(id)
    }

    pub fn adjacency_list(&self) -> Vec<Vec<usize>> {
        let mut adj = vec![Vec::new(); self.nodes.len()];
        for edge in &self.edges {
            if edge.from < adj.len() && edge.to < adj.len() {
                adj[edge.from].push(edge.to);
            }
        }
        adj
    }
}