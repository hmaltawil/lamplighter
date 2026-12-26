//! Challenges, and what comes out in the dark.

use super::Part;

#[derive(Default)]
pub struct Dares {}

impl Part for Dares {
    fn id(&self) -> &'static str {
        "dares"
    }
}
