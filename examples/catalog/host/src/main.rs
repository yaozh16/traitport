use catalog_api::CatalogModule;
use traitport::{Library, TextVisitor};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .expect("usage: catalog-host <plugin.so>");
    // The path must point to a trusted TraitPort plugin.
    let library = unsafe { Library::open(path)? };
    let module = CatalogModule::bind(library.module())?;
    let catalog = module.create();

    let mut labels = Vec::new();
    let mut collect = |label: &str| labels.push(label.to_owned());
    catalog.visit_labels(TextVisitor::new(&mut collect));
    println!("{}", labels.join(", "));
    Ok(())
}
