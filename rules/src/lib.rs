//! The rules of getting on in the world: money, what is carried, what can be
//! made better and what that changes, standing, and which lands are open.
//! See DESIGN.md.

pub mod aims;
pub mod goods;
pub mod making;
pub mod orders;
pub mod pack;
pub mod wants;
pub mod works;

pub use aims::{Aim, Short};
pub use goods::{item, Item, Sort};
pub use pack::{Given, Pack, Reward};
pub use wants::{Slot, Wardrobe, WANTS};
pub use works::{work, Stat, Stats, Work};
