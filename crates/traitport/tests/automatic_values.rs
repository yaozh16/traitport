//! Ordinary value bindings negotiate borrowing, ownership transfer and codec fallbacks.
#[path = "automatic_values/arguments.rs"]
mod arguments;
#[path = "automatic_values/codecs.rs"]
mod codecs;
#[path = "automatic_values/compatibility.rs"]
mod compatibility;
#[path = "automatic_values/mixed.rs"]
mod mixed;
#[path = "automatic_values/shapes.rs"]
mod shapes;
#[path = "automatic_values/sharing.rs"]
mod sharing;
#[path = "automatic_values/transport.rs"]
mod transport;

#[path = "automatic_values/dispatch.rs"]
mod dispatch;
