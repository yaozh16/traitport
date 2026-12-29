//! Reserve a column for the root, then fill a square grid in insertion order.
use layout_api::{Placement, PlacementModule, Position, Tree};

#[derive(Default)]
struct Grid;

impl Placement for Grid {
    fn place(&self, tree: &Tree) -> Vec<Position> {
        let count = tree.children.len();
        let side = (count.saturating_sub(1) as f64).sqrt().ceil().max(1.) as usize;
        (0..count)
            .map(|i| match i {
                0 => Position {
                    x: 0.,
                    y: (side - 1) as f64 * tree.row / 2.,
                },
                _ => Position {
                    x: (1 + (i - 1) % side) as f64 * tree.column,
                    y: ((i - 1) / side) as f64 * tree.row,
                },
            })
            .collect()
    }
}

traitport::export!(PlacementModule => Grid);
