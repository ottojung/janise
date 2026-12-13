use super::{NAME, Path, Receipt, Valuation, Value, fs, registry, valuation};

impl Receipt {
    pub fn read(dir: &Path) -> Option<Receipt> {
        let path = dir.join(NAME);
        if !fs::symlink_metadata(&path).ok()?.is_file() {
            return None;
        }
        let data: Value = serde_json::from_reader(fs::File::open(path).ok()?).ok()?;
        let value = valuation::parse(data.get("valuation")?.to_string().as_bytes()).ok()?;
        let registration = data["registration"]
            .as_str()
            .map(registry::decode)
            .transpose()
            .ok()?;
        let original = registry::decode(data["original"].as_str()?).ok()?;
        if !original.is_absolute() || !matches!(value, Valuation::Finite(_)) {
            return None;
        }
        Some(Receipt {
            original,
            registration,
            value,
        })
    }
}
