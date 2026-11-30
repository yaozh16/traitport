//! Exercise both entry signatures and the fallback factory through an extended export.
use super::*;

#[test]
fn one_view_and_multiple_views_borrow_through_the_same_object() {
    static EXPORTS: &[traitport::__private::Export] =
        &[ReaderModule::export_single_record::<Counter>()];
    let root = Root::new(EXPORTS);
    let mut reader = ReaderSingleRecordModule::bind(unsafe { root.module() })
        .unwrap()
        .create();
    let rows = [Row {
        id: 3,
        pair: Pair([7, -4], true),
    }];
    let flags = [true];
    let label = String::from("多");
    assert_eq!(
        reader.read(&rows, &label, &flags),
        [
            rows.as_ptr() as usize,
            flags.as_ptr() as usize,
            10,
            1,
            label.as_ptr() as usize
        ]
    );
    assert_eq!(reader.empty(&[(); 37]), 37);
    assert_eq!(reader.text_address(&label), label.as_ptr() as usize);
    assert_eq!(reader.count(), 1);
}

#[test]
fn a_different_native_layout_keeps_the_extended_providers_value_codec() {
    static MATCHED: &[traitport::__private::Export] =
        &[compact::AddressModule::export_single_record::<Counter>()];
    static PADDED: &[traitport::__private::Export] =
        &[aligned::AddressModule::export_single_record::<Counter>()];
    let rows = [compact::Entry(true, 11), compact::Entry(true, 7)];
    for (exports, direct) in [(MATCHED, true), (PADDED, false)] {
        let root = Root::new(exports);
        let module = unsafe { root.module() };
        assert!(ChangedSingleRecordModule::bind(module).is_err());
        let reader = compact::AddressSingleRecordModule::bind(module)
            .unwrap()
            .create();
        let [p, sum] = compact::Address::address(&reader, &rows);
        assert_eq!(p == rows.as_ptr() as usize, direct);
        assert_eq!(sum, 18);
    }
    let root = Root::new(MATCHED);
    let reader = aligned::AddressSingleRecordModule::bind(unsafe { root.module() })
        .unwrap()
        .create();
    let padded = [aligned::Entry(true, 9); 3];
    let [p, sum] = aligned::Address::address(&reader, &padded);
    assert_ne!(p, padded.as_ptr() as usize);
    assert_eq!(sum, 27);
}

#[interface(id = "test.single-view-codecs", version = 1)]
trait Report {
    fn annotate(&mut self, titles: Vec<String>, #[traitport(borrow)] rows: &[Pair]) -> String;
    fn framed(&self, #[traitport(borrow)] prefix: &[u32], count: Framed, tail: &[u16]) -> usize;
}
impl Report for Counter {
    fn annotate(&mut self, titles: Vec<String>, rows: &[Pair]) -> String {
        self.0 += rows.len();
        format!("{} {} {}", titles.join(","), rows[0].0[1], self.0)
    }
    fn framed(&self, prefix: &[u32], count: Framed, tail: &[u16]) -> usize {
        self.0 + prefix[0] as usize + count.0 as usize + usize::from(tail[0])
    }
}

#[test]
fn owned_arguments_and_results_work_and_framed_codecs_keep_the_full_request() {
    static EXPORTS: &[traitport::__private::Export] =
        &[ReportModule::export_single_record::<Counter>()];
    let root = Root::new(EXPORTS);
    let mut report = ReportSingleRecordModule::bind(unsafe { root.module() })
        .unwrap()
        .create();
    let rows = [Pair([7, -3], true); 3];
    assert_eq!(
        report.annotate(vec!["α".into(), "β".into()], &rows),
        "α,β -3 3"
    );
    assert_eq!(report.framed(&[7], Framed(2), &[9]), 21);
}
