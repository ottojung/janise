//! Read-only access to files and directories under the root.

mod beneath;
mod dir;
mod entries;
mod filestat;
mod listing;
mod open;
mod paths;
mod stat;

use super::{Handle, MODULE, State, errno, mem};

pub use dir::link as dir_link;
pub use open::link as open_link;
pub use stat::link as stat_link;
