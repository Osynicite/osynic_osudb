pub trait Bit {
    /// Return whether the bit at `pos` is set.
    fn test_bit(&self, pos: u32) -> bool;

    /// Set or clear the bit at `pos`.
    fn assign_bit(&mut self, pos: u32, val: bool);
}

macro_rules! impl_bit {
    (@ $ty:ty) => {
        impl Bit for $ty {
            fn test_bit(&self, pos: u32) -> bool {
                (*self & 1 << pos) != 0
            }
            fn assign_bit(&mut self, pos: u32, val: bool) {
                *self = (*self & !(1<<pos)) | ((val as Self)<<pos);
            }
        }
    };
    ($($ty:ty),*) => {
        $(
            impl_bit!(@ $ty);
        )*
    }
}

impl_bit!(u8, u16, u32, u64);
