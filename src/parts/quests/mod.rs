//! The people of the lands and what they ask.

use super::Part;

#[derive(Default)]
pub struct Quests {}

impl Part for Quests {
    fn id(&self) -> &'static str {
        "quests"
    }
}
