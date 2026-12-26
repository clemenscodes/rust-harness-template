use alpha::alpha;
use beta::gamma as beta;

pub fn select_bytes() -> impl Iterator<Item = u8> + use<'_> {
    let bytes: Vec<u8> = Vec::new();
    bytes.into_iter()
}

pub struct Holder {
    pub inner: alpha::Thing,
    pub outer: beta::Thing,
}
