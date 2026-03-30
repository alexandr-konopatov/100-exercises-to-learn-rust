// TODO: Implement the `From` trait for the `WrappingU32` type to make `example` compile.

pub struct WrappingU32 {
    value: u32,
}
impl WrappingU32 {
    pub fn new(value: u32) -> WrappingU32 {
        WrappingU32 {
            value: value,
        }
    } 
}
impl From<u32> for WrappingU32 {
    fn from(target: T) -> WrappingU32 {
        WrappingU32::new(target)
    }
}

fn example() {
    let wrapping: WrappingU32 = 42.into();
    let wrapping = WrappingU32::from(42);
}
