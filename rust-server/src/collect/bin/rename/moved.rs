use super::PathBuf;

pub struct Moved {
    pub original: PathBuf,
    pub payload: PathBuf,
}

pub struct Transfer {
    pub entries: Vec<Moved>,
    pub retained: bool,
}
