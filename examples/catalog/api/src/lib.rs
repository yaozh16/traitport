use traitport::interface;

#[interface(id = "org.traitport.examples.catalog", version = 1)]
pub trait Catalog {
    fn create() -> Self;
    fn visit_labels(&self, visitor: traitport::TextVisitor<'_>);
}
