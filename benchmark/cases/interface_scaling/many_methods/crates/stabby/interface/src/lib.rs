//! Independent contracts for one, four, sixteen and sixty-four methods.
use stabby::libloading::StabbyLibrary;
pub use stabby::str::Str;
#[stabby::stabby]
pub trait Methods1 {
    extern "C" fn method0(&self, input: u64, text: Str<'_>) -> u64;
}
pub type Object1 = stabby::dynptr!(stabby::boxed::Box<dyn Methods1>);
pub type Factory1 = unsafe extern "C" fn() -> Object1;
#[stabby::stabby]
pub trait Methods4 {
    extern "C" fn method0(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method1(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method2(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method3(&self, input: u64, text: Str<'_>) -> u64;
}
pub type Object4 = stabby::dynptr!(stabby::boxed::Box<dyn Methods4>);
pub type Factory4 = unsafe extern "C" fn() -> Object4;
#[stabby::stabby]
pub trait Methods16 {
    extern "C" fn method0(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method1(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method2(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method3(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method4(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method5(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method6(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method7(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method8(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method9(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method10(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method11(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method12(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method13(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method14(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method15(&self, input: u64, text: Str<'_>) -> u64;
}
pub type Object16 = stabby::dynptr!(stabby::boxed::Box<dyn Methods16>);
pub type Factory16 = unsafe extern "C" fn() -> Object16;
#[stabby::stabby]
pub trait Methods64 {
    extern "C" fn method0(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method1(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method2(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method3(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method4(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method5(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method6(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method7(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method8(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method9(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method10(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method11(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method12(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method13(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method14(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method15(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method16(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method17(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method18(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method19(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method20(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method21(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method22(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method23(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method24(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method25(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method26(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method27(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method28(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method29(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method30(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method31(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method32(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method33(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method34(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method35(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method36(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method37(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method38(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method39(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method40(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method41(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method42(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method43(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method44(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method45(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method46(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method47(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method48(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method49(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method50(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method51(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method52(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method53(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method54(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method55(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method56(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method57(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method58(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method59(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method60(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method61(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method62(&self, input: u64, text: Str<'_>) -> u64;
    extern "C" fn method63(&self, input: u64, text: Str<'_>) -> u64;
}
pub type Object64 = stabby::dynptr!(stabby::boxed::Box<dyn Methods64>);
pub type Factory64 = unsafe extern "C" fn() -> Object64;
pub fn load(path: &std::path::Path) -> libloading::Library {
    unsafe { libloading::Library::new(path) }.unwrap()
}
pub fn bind1(image: &libloading::Library) -> Factory1 {
    unsafe { *image.get_stabbied::<Factory1>(b"create1").unwrap() }
}
pub fn bind4(image: &libloading::Library) -> Factory4 {
    unsafe { *image.get_stabbied::<Factory4>(b"create4").unwrap() }
}
pub fn bind16(image: &libloading::Library) -> Factory16 {
    unsafe { *image.get_stabbied::<Factory16>(b"create16").unwrap() }
}
pub fn bind64(image: &libloading::Library) -> Factory64 {
    unsafe { *image.get_stabbied::<Factory64>(b"create64").unwrap() }
}
