//! Things to gather and collect, and making things of them.

use super::Part;

#[derive(Default)]
pub struct Finds {}

impl Part for Finds {
    fn id(&self) -> &'static str {
        "finds"
    }
}
