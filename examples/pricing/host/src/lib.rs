//! Load the selected rule plugins and apply them to the input price in order.
use traitport::Library;
use price_rule::PriceRuleModule;
use std::{env, error::Error};

pub fn run() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let mut price = args
        .next()
        .ok_or("usage: price-host PRICE [PLUGIN SETTING]...")?
        .parse()?;
    let mut libraries = Vec::new();
    while let Some(path) = args.next() {
        let setting = args.next().ok_or("missing plugin setting")?.parse()?;
        // Paths are selected by the operator and refer to trusted local plugins.
        libraries.push((unsafe { Library::open(path)? }, setting));
    }
    let rules = libraries
        .iter()
        .map(|(library, setting)| {
            PriceRuleModule::bind(library.module()).map(|module| module.create(*setting))
        })
        .collect::<Result<Vec<_>, _>>()?;
    for rule in &rules {
        price = rule.apply(price);
    }
    println!("{price}");
    Ok(())
}

/// Entry for the paired PIE launcher. The image stays loaded until process exit.
#[unsafe(no_mangle)]
pub extern "C" fn traitport_application_v1() -> i32 {
    match run() {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("{error}");
            1
        }
    }
}
