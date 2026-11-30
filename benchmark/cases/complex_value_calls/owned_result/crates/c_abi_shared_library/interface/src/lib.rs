//! C result fields borrow an independently owned plugin allocation until release.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Slice<T> {
    pub data: *const T,
    pub len: usize,
}
impl<T> Slice<T> {
    pub fn from_slice(slice: &[T]) -> Self {
        Self {
            data: slice.as_ptr(),
            len: slice.len(),
        }
    }
    unsafe fn borrow(&self) -> &[T] {
        unsafe { std::slice::from_raw_parts(self.data, self.len) }
    }
}
#[repr(C)]
pub struct RawReport {
    pub owner: *mut (),
    pub id: u64,
    pub title: Slice<u8>,
    pub tags: Slice<Slice<u8>>,
    pub values: Slice<u64>,
    pub release: unsafe extern "C" fn(*mut ()),
}

/// Owns a provider result whose pointers and release entry were established by its factory.
pub struct Report {
    raw: RawReport,
}
impl Report {
    /// # Safety
    /// The result must have a unique owner, valid UTF-8 and valid field storage until
    /// `release(owner)` destroys it. The provider code must remain loaded through release.
    unsafe fn from_raw(raw: RawReport) -> Self {
        Self { raw }
    }
}
impl Report {
    pub fn id(&self) -> u64 {
        self.raw.id
    }
    pub fn title(&self) -> &str {
        unsafe { std::str::from_utf8_unchecked(self.raw.title.borrow()) }
    }
    pub fn tag_count(&self) -> usize {
        self.raw.tags.len
    }
    pub fn tag(&self, index: usize) -> &str {
        unsafe { std::str::from_utf8_unchecked(self.raw.tags.borrow()[index].borrow()) }
    }
    pub fn values(&self) -> &[u64] {
        unsafe { self.raw.values.borrow() }
    }
}
impl Drop for Report {
    fn drop(&mut self) {
        unsafe { (self.raw.release)(self.raw.owner) };
    }
}
#[repr(C)]
pub struct Factory {
    pub create: unsafe extern "C" fn() -> *mut (),
    pub build: unsafe extern "C" fn(*const (), u64) -> RawReport,
    pub destroy: unsafe extern "C" fn(*mut ()),
}
pub struct Object {
    state: *mut (),
    factory: &'static Factory,
}
impl Object {
    /// # Safety
    /// Factory entries must agree on the state representation. Each build must return
    /// a unique RawReport valid independently of this object until its release entry runs.
    /// All provider code must remain loaded through object and result destruction.
    pub unsafe fn new(factory: &'static Factory) -> Self {
        Self {
            state: unsafe { (factory.create)() },
            factory,
        }
    }
    pub fn build(&self, request: u64) -> Report {
        // Construction established the factory contract. The raw owner stays private
        // after adoption so safe callers cannot replace its pointers or release entry.
        unsafe { Report::from_raw((self.factory.build)(self.state, request)) }
    }
}
impl Drop for Object {
    fn drop(&mut self) {
        unsafe { (self.factory.destroy)(self.state) };
    }
}
pub fn load(path: &std::path::Path) -> &'static Factory {
    let image = Box::leak(Box::new(unsafe { libloading::Library::new(path) }.unwrap()));
    unsafe { &**image.get::<*const Factory>(b"FACTORY").unwrap() }
}
