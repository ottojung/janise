mod read;
use serde_json::Value;

use super::{Path, PathBuf, Valuation, fs, io, registry, valuation};
use serde_json::json;
use std::io::Write;

pub const NAME: &str = "receipt.json";

#[derive(Clone)]
pub struct Receipt {
    pub original: PathBuf,
    pub registration: Option<PathBuf>,
    pub value: Valuation,
}

impl Receipt {
    pub fn write(&self, dir: &Path) -> io::Result<()> {
        let Valuation::Finite(value) = &self.value else {
            return Err(io::Error::other("cannot bin an infinite valuation"));
        };
        let text = json!({
            "original": registry::encode(&self.original),
            "registration": self.registration.as_deref().map(registry::encode),
            "valuation": {
                "permanent_loss": value.permanent_loss.name(),
                "recovery_seconds": value.recovery_seconds,
                "text": value.text
            }
        });
        let mut file = fs::File::create_new(dir.join(NAME))?;
        file.write_all(text.to_string().as_bytes())?;
        file.sync_all()?;
        fs::File::open(dir)?.sync_all()
    }

    pub fn describe(&self) -> String {
        valuation::describe(self.registration.as_deref(), Some(&self.value))
    }
}
