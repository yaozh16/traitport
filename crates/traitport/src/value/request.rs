//! Size and fill fixed-width requests in the caller's stack frame.
use super::AbiValue;

pub const fn argument_width<T: AbiValue>() -> Option<usize> {
    match T::FIXED_ARGUMENT {
        Some((width, _)) => Some(width),
        None => None,
    }
}

pub const fn request_stack_size(widths: &[Option<usize>]) -> Option<usize> {
    // Bound the frame of each nested call. The proxy reserves only the actual
    // wire size, including zero for a method with only zero-width arguments.
    const MAX_STACK_BYTES: usize = 256;
    let mut total = 0;
    let mut index = 0;
    while index < widths.len() {
        match widths[index] {
            Some(width) if width <= MAX_STACK_BYTES - total => total += width,
            _ => return None,
        }
        index += 1;
    }
    Some(total)
}

#[inline]
pub fn write_argument<'a, T: AbiValue>(value: &T, output: &'a mut [u8]) -> &'a mut [u8] {
    // The generated proxy checks every argument's width before choosing storage.
    let (width, write) = T::FIXED_ARGUMENT.unwrap();
    let (argument, rest) = output.split_at_mut(width);
    write(value, argument);
    rest
}
