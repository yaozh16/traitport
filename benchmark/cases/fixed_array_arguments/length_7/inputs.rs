//! Page-aligned input for all hosts in this benchmark case.

type Rows = [[u64; 7]; 8];

pub struct Inputs {
    words: Box<[u64]>,
    first: usize,
}

impl Inputs {
    pub fn new() -> Self {
        // sysconf takes no pointers and returns the operating system's base page size.
        let page_bytes = usize::try_from(unsafe { libc::sysconf(libc::_SC_PAGESIZE) })
            .expect("cannot determine the system page size");
        let input_words = size_of::<Rows>() / size_of::<u64>();
        // Leave room to reach the next page boundary while keeping the rows contiguous.
        let mut words = vec![0u64; page_bytes / size_of::<u64>() + input_words].into_boxed_slice();
        let first = words.as_ptr().align_offset(page_bytes);
        for (i, input) in words[first..first + input_words].iter_mut().enumerate() {
            *input = i as u64 * 7919 + 31;
        }
        Self { words, first }
    }

    pub fn rows(&self) -> &Rows {
        let (rows, _) = self.words[self.first..].as_chunks::<7>();
        rows.first_chunk::<8>().unwrap()
    }
}
