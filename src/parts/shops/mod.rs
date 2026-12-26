//! Traders, what they buy and sell, and having things made better.

use super::Part;

#[derive(Default)]
pub struct Shops {}

impl Part for Shops {
    fn id(&self) -> &'static str {
        "shops"
    }
}
