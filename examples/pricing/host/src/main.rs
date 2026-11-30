//! Run the same pricing application as an ordinary executable.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    price_host::run()
}
