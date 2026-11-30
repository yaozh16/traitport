use catalog_api::{Catalog, CatalogModule};
use traitport::TextVisitor;

struct Stationery {
    labels: Vec<String>,
}

impl Catalog for Stationery {
    fn create() -> Self {
        Self {
            labels: vec![String::from("Notebook"), String::from("Pencil")],
        }
    }

    fn visit_labels(&self, mut visitor: TextVisitor<'_>) {
        for label in &self.labels {
            visitor.visit(label);
        }
    }
}

traitport::export!(CatalogModule => Stationery);
