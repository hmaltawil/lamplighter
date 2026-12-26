//! VeloForge reads routes from FIT files; the web game has none
//! to read, only the route code that would.

pub struct Message {
    pub global: u16,
}

impl Message {
    pub fn int(&self, _field: u8) -> Option<i64> {
        None
    }
}
