//! C-layout record views and a plugin-owned stateless inspector.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Slice<T> {
    pub data: *const T,
    pub len: usize,
}
impl<T> Slice<T> {
    pub fn new(values: &[T]) -> Self {
        Self {
            data: values.as_ptr(),
            len: values.len(),
        }
    }
    /// # Safety
    /// The source slice must remain alive and immutable for the returned borrow.
    pub unsafe fn as_slice<'a>(&self) -> &'a [T] {
        unsafe { std::slice::from_raw_parts(self.data, self.len) }
    }
}
#[repr(C)]
pub struct Header {
    pub id: u64,
    pub title: Slice<u8>,
}
#[repr(C)]
pub struct Payload {
    pub tags: Slice<Slice<u8>>,
    pub values: Slice<u64>,
}
#[repr(C)]
pub struct Record {
    pub header: Header,
    pub payload: Payload,
}
#[repr(C)]
pub struct Factory {
    pub create: unsafe extern "C" fn() -> *mut (),
    pub inspect: unsafe extern "C" fn(*const (), *const Header, *const Payload) -> u64,
    pub destroy: unsafe extern "C" fn(*mut ()),
}
pub struct Object {
    state: *mut (),
    factory: &'static Factory,
}
impl Object {
    /// # Safety
    /// The trusted factory must create and destroy compatible state and obey its
    /// method borrow contracts. Its code must remain loaded through destruction.
    pub unsafe fn new(factory: &'static Factory) -> Self {
        Self {
            state: unsafe { (factory.create)() },
            factory,
        }
    }
    /// # Safety
    /// Both arguments and every nested slice must point to live immutable input storage.
    pub unsafe fn inspect(&self, header: &Header, payload: &Payload) -> u64 {
        unsafe { (self.factory.inspect)(self.state, header, payload) }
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
