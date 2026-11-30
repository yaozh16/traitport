//! Bind regular and composed calls to the same provider state and destructor.
use traitport::{interface, Root};
use std::cell::Cell;

#[interface(id = "tests.ledger", version = 1)]
trait Ledger {
    fn open(seed: u64) -> Self;
    fn add(&mut self, value: u64) -> u64;
    fn balance(&self) -> u64;

    #[operation(version = 2)]
    fn post(&mut self, amounts: &mut [u64]) {
        for entry in amounts {
            *entry = self.add(*entry);
        }
    }

    #[operation]
    fn fee(&self) -> u64;
}

thread_local! {
    static CLOSED: Cell<(u64, u64)> = const { Cell::new((0, 0)) };
}
struct Cash(u64);
impl Ledger for Cash {
    fn open(seed: u64) -> Self {
        Self(seed)
    }
    fn balance(&self) -> u64 {
        self.0
    }
    fn add(&mut self, value: u64) -> u64 {
        self.0 += value;
        self.0
    }
}
impl Drop for Cash {
    fn drop(&mut self) {
        CLOSED.set((self.0, CLOSED.get().1));
    }
}

struct Account {
    entries: Vec<u64>,
}
impl Ledger for Account {
    fn open(seed: u64) -> Self {
        Self {
            entries: vec![seed],
        }
    }
    fn balance(&self) -> u64 {
        *self.entries.last().unwrap()
    }
    fn add(&mut self, value: u64) -> u64 {
        let total = self.balance() + value;
        self.entries.push(total);
        total
    }
}
impl LedgerOperations for Account {
    fn fee(&self) -> u64 {
        self.entries.len() as u64
    }
}
impl Drop for Account {
    fn drop(&mut self) {
        CLOSED.set((CLOSED.get().0, self.fee()));
    }
}

#[test]
fn directory_owns_the_factory_base_methods_operations_and_destructor() {
    let root = Root::new(
        const {
            &[
                LedgerModule::export::<Cash>(),
                LedgerModule::export_operations::<Account>(),
            ]
        },
    );
    let module = unsafe { root.module() };
    let cash = LedgerModule::bind(module).unwrap().open(90);
    let mut account = LedgerOperationsModule::try_from(module).unwrap().open(10);
    assert_eq!(account.bind_add()(1), 11);
    let mut entries = [3, 4, 1];
    account.post(&mut entries);
    assert_eq!(entries, [14, 18, 19]);
    assert_eq!(account.bind_balance()(), 19);
    assert_eq!(account.fee(), 5);
    assert_eq!(cash.balance(), 90);
    drop(account);
    drop(cash);
    assert_eq!(CLOSED.get(), (90, 5));
}

mod next {
    use traitport::interface;
    #[interface(id = "tests.ledger", version = 1)]
    pub trait Ledger {
        fn open(seed: u64) -> Self;
        fn add(&mut self, value: u64) -> u64;
        fn balance(&self) -> u64;
        #[operation(version = 3)]
        fn post(&mut self, amounts: &mut [u64]);
        #[operation]
        fn fee(&self) -> u64;
    }
}

#[test]
fn missing_or_changed_operations_leave_the_original_contract_available() {
    let old = Root::new(const { &[LedgerModule::export::<Cash>()] });
    let module = unsafe { old.module() };
    assert!(LedgerOperationsModule::try_from(module).is_err());
    assert_eq!(
        next::LedgerModule::bind(module).unwrap().open(23).balance(),
        23
    );
    let root = Root::new(const { &[LedgerModule::export_operations::<Account>()] });
    assert!(next::LedgerOperationsModule::try_from(unsafe { root.module() }).is_err());
}
