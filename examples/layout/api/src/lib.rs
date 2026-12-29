//! A rooted tree and its node positions in insertion order.
use traitport::{interface, AbiValue};

/// Node zero is the root. Each child belongs to one parent.
#[derive(AbiValue)]
pub struct Tree {
    pub children: Vec<Vec<usize>>,
    pub column: f64,
    pub row: f64,
}

#[derive(AbiValue, Default, Clone, Copy)]
pub struct Position {
    pub x: f64,
    pub y: f64,
}

#[interface(id = "example.tree-placement", version = 1)]
pub trait Placement {
    /// Return one top-left position per node. The host routes the links.
    fn place(&self, tree: &Tree) -> Vec<Position>;
}
