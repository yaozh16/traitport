//! Independent plugin-side declarations for the end-to-end binding tests.

use std::{
    cell::Cell,
    sync::atomic::{AtomicU64, Ordering},
};

mod arrays;
mod values;

static DROPS: AtomicU64 = AtomicU64::new(0);

#[traitport::interface(id = "test.counter", version = 7)]
pub trait Counter {
    fn create(seed: u64) -> Self;
    fn add(&mut self, amount: u64);
    fn total(&self, values: &[u64]) -> u64;
    fn alignment(&self) -> usize;
}

#[repr(align(128))]
struct CounterState([u64; 9]);
impl Counter for CounterState {
    fn create(seed: u64) -> Self {
        Self([seed; 9])
    }
    fn add(&mut self, amount: u64) {
        self.0[8] += amount;
    }
    fn total(&self, values: &[u64]) -> u64 {
        self.0[8] + values.iter().sum::<u64>()
    }
    fn alignment(&self) -> usize {
        self as *const Self as usize % 128
    }
}
impl Drop for CounterState {
    fn drop(&mut self) {
        DROPS.fetch_add(1, Ordering::Relaxed);
    }
}

#[traitport::interface(id = "test.meter", version = 1)]
pub trait Meter {
    fn create() -> Self;
    fn tick(&self) -> u64;
    fn drops(&self) -> u64;
}

struct Local(Cell<u64>);
impl Meter for Local {
    fn create() -> Self {
        Self(Cell::new(0))
    }
    fn tick(&self) -> u64 {
        self.0.set(self.0.get() + 1);
        self.0.get()
    }
    fn drops(&self) -> u64 {
        DROPS.load(Ordering::Relaxed)
    }
}
impl Drop for Local {
    fn drop(&mut self) {
        DROPS.fetch_add(1, Ordering::Relaxed);
    }
}

#[traitport::interface(id = "test.seeded", version = 1)]
pub trait Seeded {
    fn prepare(seed: u64, inputs: &[u64]) -> Self;
    fn apply(&mut self, inputs: &[u64]) -> u64;
}
impl Seeded for CounterState {
    fn prepare(seed: u64, inputs: &[u64]) -> Self {
        <Self as Counter>::create(seed + inputs.iter().sum::<u64>())
    }
    fn apply(&mut self, inputs: &[u64]) -> u64 {
        self.0[8] += inputs.iter().sum::<u64>();
        self.0[8]
    }
}

#[traitport::interface(id = "test.binary-scan", version = 1)]
pub trait BinaryScan {
    fn create() -> Self;
    fn scan(&self, rows: traitport::ByteVisitor<'_>) -> usize;
    fn columns(&self, names: traitport::TextVisitor<'_>);
}

struct Scan;
impl BinaryScan for Scan {
    fn create() -> Self {
        Self
    }
    fn columns(&self, mut names: traitport::TextVisitor<'_>) {
        for name in ["id", "名称", "payload"] {
            names.visit(name);
        }
    }
    fn scan(&self, mut rows: traitport::ByteVisitor<'_>) -> usize {
        let mut count = 0;
        for row in [&[][..], &[0, 255], &[42]] {
            count += 1;
            if !rows.visit(row) {
                break;
            }
        }
        count
    }
}

// Keep the existing native extensions alongside a value interface in one directory.
#[unsafe(no_mangle)]
pub extern "C" fn traitport_root_v1() -> traitport::Root {
    use traitport::__private::Export;
    static EXPORTS: [Export; 21 + values::DocumentsModule::exports::<values::Store>().len()] =
        Export::flatten(&[
            &[
                BinaryScanModule::export::<Scan>(),
                CounterModule::export::<CounterState>(),
                CounterModule::export_buffered::<CounterState>(),
                CounterModule::export_packed::<CounterState>(),
                CounterModule::export_heap::<CounterState>(),
                CounterModule::export_transient::<CounterState>(),
                MeterModule::export::<Local>(),
                MeterModule::export_buffered::<Local>(),
                MeterModule::export_packed::<Local>(),
                MeterModule::export_heap::<Local>(),
                MeterModule::export_transient::<Local>(),
                SeededModule::export::<CounterState>(),
                SeededModule::export_buffered::<CounterState>(),
                SeededModule::export_packed::<CounterState>(),
                SeededModule::export_heap::<CounterState>(),
                SeededModule::export_transient::<CounterState>(),
                arrays::ArraysModule::export::<arrays::State>(),
                arrays::ArraysModule::export_buffered::<arrays::State>(),
                arrays::ArraysModule::export_packed::<arrays::State>(),
                arrays::ArraysModule::export_heap::<arrays::State>(),
                arrays::ArraysModule::export_transient::<arrays::State>(),
            ],
            values::DocumentsModule::exports::<values::Store>(),
        ]);
    traitport::Root::new(&EXPORTS)
}
