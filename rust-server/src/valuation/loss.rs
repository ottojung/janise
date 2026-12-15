/// Expected residual harm after practical recovery, in ascending order:
/// UNKNOWN is above NONE and below every known loss.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Loss {
    None,
    Unknown,
    Minor,
    Major,
    Critical,
}

impl Loss {
    pub fn name(self) -> &'static str {
        ["NONE", "UNKNOWN", "MINOR", "MAJOR", "CRITICAL"][self as usize]
    }
}
