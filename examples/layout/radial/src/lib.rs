//! Give each child a sector and put each generation on a larger ring.
use layout_api::{Placement, PlacementModule, Position, Tree};
use std::f64::consts::{FRAC_PI_2, TAU};

#[derive(Default)]
struct Radial;

impl Placement for Radial {
    fn place(&self, tree: &Tree) -> Vec<Position> {
        let mut points = vec![Position::default(); tree.children.len()];
        if points.is_empty() {
            return points;
        }

        // Split the parent's arc evenly among its children.
        let mut stack = vec![(0, 0., FRAC_PI_2, TAU)];
        while let Some((node, depth, angle, arc)) = stack.pop() {
            points[node] = Position {
                x: depth * angle.cos() * tree.column,
                y: depth * angle.sin() * tree.row,
            };
            let children = &tree.children[node];
            if !children.is_empty() {
                let sector = arc / children.len() as f64;
                for (i, &child) in children.iter().enumerate() {
                    let center = angle - arc / 2. + (i as f64 + 0.5) * sector;
                    stack.push((child, depth + 1., center, sector));
                }
            }
        }
        // Topolayout accepts nonnegative top-left coordinates.
        let min_x = points.iter().map(|p| p.x).fold(0., f64::min);
        let min_y = points.iter().map(|p| p.y).fold(0., f64::min);
        for point in &mut points {
            point.x -= min_x;
            point.y -= min_y;
        }
        points
    }
}

traitport::export!(PlacementModule => Radial);
