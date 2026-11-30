//! Independent state and calculations behind each interface method.
pub struct Provider {
    seed: u64,
}
impl Default for Provider {
    fn default() -> Self {
        Self { seed: 17 }
    }
}
impl Provider {
    fn calculate(&self, method: u32, input: u64, text: &str) -> u64 {
        input.rotate_left(method % 63 + 1).wrapping_add(self.seed)
            ^ (text.len() as u64).wrapping_mul(0x10001)
            ^ u64::from(text.as_bytes().first().copied().unwrap_or(0))
    }
}
impl api::Methods1 for Provider {
    extern "C" fn method0(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(0, input, text.as_str())
    }
}
impl api::Methods4 for Provider {
    extern "C" fn method0(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(0, input, text.as_str())
    }
    extern "C" fn method1(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(1, input, text.as_str())
    }
    extern "C" fn method2(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(2, input, text.as_str())
    }
    extern "C" fn method3(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(3, input, text.as_str())
    }
}
impl api::Methods16 for Provider {
    extern "C" fn method0(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(0, input, text.as_str())
    }
    extern "C" fn method1(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(1, input, text.as_str())
    }
    extern "C" fn method2(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(2, input, text.as_str())
    }
    extern "C" fn method3(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(3, input, text.as_str())
    }
    extern "C" fn method4(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(4, input, text.as_str())
    }
    extern "C" fn method5(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(5, input, text.as_str())
    }
    extern "C" fn method6(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(6, input, text.as_str())
    }
    extern "C" fn method7(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(7, input, text.as_str())
    }
    extern "C" fn method8(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(8, input, text.as_str())
    }
    extern "C" fn method9(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(9, input, text.as_str())
    }
    extern "C" fn method10(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(10, input, text.as_str())
    }
    extern "C" fn method11(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(11, input, text.as_str())
    }
    extern "C" fn method12(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(12, input, text.as_str())
    }
    extern "C" fn method13(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(13, input, text.as_str())
    }
    extern "C" fn method14(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(14, input, text.as_str())
    }
    extern "C" fn method15(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(15, input, text.as_str())
    }
}
impl api::Methods64 for Provider {
    extern "C" fn method0(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(0, input, text.as_str())
    }
    extern "C" fn method1(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(1, input, text.as_str())
    }
    extern "C" fn method2(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(2, input, text.as_str())
    }
    extern "C" fn method3(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(3, input, text.as_str())
    }
    extern "C" fn method4(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(4, input, text.as_str())
    }
    extern "C" fn method5(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(5, input, text.as_str())
    }
    extern "C" fn method6(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(6, input, text.as_str())
    }
    extern "C" fn method7(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(7, input, text.as_str())
    }
    extern "C" fn method8(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(8, input, text.as_str())
    }
    extern "C" fn method9(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(9, input, text.as_str())
    }
    extern "C" fn method10(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(10, input, text.as_str())
    }
    extern "C" fn method11(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(11, input, text.as_str())
    }
    extern "C" fn method12(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(12, input, text.as_str())
    }
    extern "C" fn method13(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(13, input, text.as_str())
    }
    extern "C" fn method14(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(14, input, text.as_str())
    }
    extern "C" fn method15(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(15, input, text.as_str())
    }
    extern "C" fn method16(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(16, input, text.as_str())
    }
    extern "C" fn method17(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(17, input, text.as_str())
    }
    extern "C" fn method18(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(18, input, text.as_str())
    }
    extern "C" fn method19(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(19, input, text.as_str())
    }
    extern "C" fn method20(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(20, input, text.as_str())
    }
    extern "C" fn method21(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(21, input, text.as_str())
    }
    extern "C" fn method22(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(22, input, text.as_str())
    }
    extern "C" fn method23(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(23, input, text.as_str())
    }
    extern "C" fn method24(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(24, input, text.as_str())
    }
    extern "C" fn method25(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(25, input, text.as_str())
    }
    extern "C" fn method26(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(26, input, text.as_str())
    }
    extern "C" fn method27(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(27, input, text.as_str())
    }
    extern "C" fn method28(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(28, input, text.as_str())
    }
    extern "C" fn method29(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(29, input, text.as_str())
    }
    extern "C" fn method30(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(30, input, text.as_str())
    }
    extern "C" fn method31(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(31, input, text.as_str())
    }
    extern "C" fn method32(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(32, input, text.as_str())
    }
    extern "C" fn method33(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(33, input, text.as_str())
    }
    extern "C" fn method34(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(34, input, text.as_str())
    }
    extern "C" fn method35(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(35, input, text.as_str())
    }
    extern "C" fn method36(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(36, input, text.as_str())
    }
    extern "C" fn method37(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(37, input, text.as_str())
    }
    extern "C" fn method38(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(38, input, text.as_str())
    }
    extern "C" fn method39(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(39, input, text.as_str())
    }
    extern "C" fn method40(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(40, input, text.as_str())
    }
    extern "C" fn method41(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(41, input, text.as_str())
    }
    extern "C" fn method42(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(42, input, text.as_str())
    }
    extern "C" fn method43(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(43, input, text.as_str())
    }
    extern "C" fn method44(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(44, input, text.as_str())
    }
    extern "C" fn method45(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(45, input, text.as_str())
    }
    extern "C" fn method46(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(46, input, text.as_str())
    }
    extern "C" fn method47(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(47, input, text.as_str())
    }
    extern "C" fn method48(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(48, input, text.as_str())
    }
    extern "C" fn method49(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(49, input, text.as_str())
    }
    extern "C" fn method50(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(50, input, text.as_str())
    }
    extern "C" fn method51(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(51, input, text.as_str())
    }
    extern "C" fn method52(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(52, input, text.as_str())
    }
    extern "C" fn method53(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(53, input, text.as_str())
    }
    extern "C" fn method54(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(54, input, text.as_str())
    }
    extern "C" fn method55(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(55, input, text.as_str())
    }
    extern "C" fn method56(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(56, input, text.as_str())
    }
    extern "C" fn method57(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(57, input, text.as_str())
    }
    extern "C" fn method58(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(58, input, text.as_str())
    }
    extern "C" fn method59(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(59, input, text.as_str())
    }
    extern "C" fn method60(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(60, input, text.as_str())
    }
    extern "C" fn method61(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(61, input, text.as_str())
    }
    extern "C" fn method62(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(62, input, text.as_str())
    }
    extern "C" fn method63(&self, input: u64, text: api::Str<'_>) -> u64 {
        self.calculate(63, input, text.as_str())
    }
}
#[stabby::export]
pub unsafe extern "C" fn create1() -> api::Object1 {
    stabby::boxed::Box::new(Provider::default()).into()
}
#[stabby::export]
pub unsafe extern "C" fn create4() -> api::Object4 {
    stabby::boxed::Box::new(Provider::default()).into()
}
#[stabby::export]
pub unsafe extern "C" fn create16() -> api::Object16 {
    stabby::boxed::Box::new(Provider::default()).into()
}
#[stabby::export]
pub unsafe extern "C" fn create64() -> api::Object64 {
    stabby::boxed::Box::new(Provider::default()).into()
}
