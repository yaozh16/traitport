//! Let a native plugin place the nodes. Topolayout routes and draws the same tree.
use layout_api::{Placement, PlacementModule, Tree};
use std::{env, error::Error, fs};
use topolayout::{LayoutAlgorithm, LayoutError, LayoutOptions, NodeId, Point, Size};
use traitport::Library;

mod diagram;

struct Adapter<'a>(&'a dyn Placement);

impl LayoutAlgorithm for Adapter<'_> {
    fn place(
        &self,
        sizes: &[Size],
        edges: &[(NodeId, NodeId)],
        options: &LayoutOptions,
        positions: &mut [Point],
    ) -> Result<(), LayoutError> {
        // Only the host depends on topolayout. Plugins see a tree and cell spacing.
        let mut children = vec![Vec::new(); sizes.len()];
        for &(parent, child) in edges {
            children[parent].push(child);
        }
        let tree = Tree {
            children,
            column: sizes.iter().map(|s| s.width).fold(0., f64::max) + options.node_spacing,
            row: sizes.iter().map(|s| s.height).fold(0., f64::max) + options.rank_spacing,
        };
        let mut points = self.0.place(&tree).into_iter();
        for point in positions {
            let position = points.next().ok_or(LayoutError::InvalidSize)?;
            *point = Point {
                x: position.x,
                y: position.y,
            };
        }
        Ok(())
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args_os().skip(1);
    let path = args
        .next()
        .ok_or("usage: layout-host PLUGIN.so OUTPUT.svg")?;
    let output = args.next().ok_or("missing output path")?;
    let diagram = diagram::build()?;
    let layout = {
        // SAFETY: The operator supplies a trusted plugin and native dependencies.
        let image = unsafe { Library::open(path)? };
        let placement = PlacementModule::bind(image.module())?.create();
        diagram
            .as_graph()
            .layout_using(&diagram.options, &Adapter(&placement))?
    };

    // All geometry belongs to the host. The plugin is no longer needed.
    fs::write(output, diagram.drawing(&layout).to_string())?;
    Ok(())
}
