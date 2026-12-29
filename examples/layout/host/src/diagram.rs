//! The service map, labels and colors are common to all placement plugins.
use topolayout::{
    render::{Diagram, Icon},
    LayoutError,
};

pub fn build() -> Result<Diagram, LayoutError> {
    let mut map = Diagram::new();
    map.background("#0d1421");
    map.options.node_spacing = 28.;
    map.options.rank_spacing = 58.;
    map.render_config().node_font_weight = 600;
    map.render_config().edge_width = 2.5;
    map.add_node("Hub", 108., 44.)?
        .icon(Icon::Gateway)
        .fill("#e5efff")
        .stroke("#304e75")
        .color("#0e203a");
    // Each branch retains its color even when its position changes.
    for (service, color, fill, leaves) in [
        (
            "Web",
            "#67dec6",
            "#163739",
            [("Cache", Icon::Cache), ("Pages", Icon::Storage)],
        ),
        (
            "API",
            "#70c6fa",
            "#162e4c",
            [("Users", Icon::User), ("Data", Icon::Database)],
        ),
        (
            "Jobs",
            "#c7a4ff",
            "#302548",
            [("Queue", Icon::Queue), ("Worker", Icon::Cpu)],
        ),
    ] {
        for (parent, name, icon) in [
            ("Hub", service, Icon::Service),
            (service, leaves[0].0, leaves[0].1),
            (service, leaves[1].0, leaves[1].1),
        ] {
            map.add_node(name, 108., 44.)?
                .icon(icon)
                .fill(fill)
                .stroke(color)
                .color(color);
            map.add_edge(parent, name)?.stroke(color);
        }
    }
    Ok(map)
}
