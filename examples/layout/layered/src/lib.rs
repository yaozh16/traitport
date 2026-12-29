//! Allocate one column per leaf and center each parent over its children.
use layout_api::{Placement, PlacementModule, Position, Tree};

#[derive(Default)]
struct Layered;

impl Placement for Layered {
    fn place(&self, tree: &Tree) -> Vec<Position> {
        let mut positions = vec![Position::default(); tree.children.len()];
        if !positions.is_empty() {
            let mut next_x = 0.;
            branch(tree, &mut positions, 0, 0., &mut next_x);
        }
        positions
    }
}

fn branch(tree: &Tree, points: &mut [Position], node: usize, y: f64, next_x: &mut f64) {
    let children = &tree.children[node];
    let x = match children.as_slice() {
        [] => {
            let x = *next_x;
            *next_x += tree.column;
            x
        }
        [first, ..] => {
            for &child in children {
                branch(tree, points, child, y + tree.row, next_x);
            }
            (points[*first].x + points[*children.last().unwrap()].x) / 2.
        }
    };
    points[node] = Position { x, y };
}

traitport::export!(PlacementModule => Layered);
