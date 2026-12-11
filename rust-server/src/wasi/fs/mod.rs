//! Read-only access to files and directories under the root.

mod dir;
mod filestat;
mod listing;
mod open;
mod resolve;
mod stat;

use super::{Handle, MODULE, State, errno, mem};

pub use dir::link as dir_link;
pub use open::link as open_link;
pub use stat::link as stat_link;
