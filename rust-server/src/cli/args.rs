use std::collections::HashMap;
use std::ffi::OsString;

/// `--name VALUE` options, restricted to the names a command accepts.
pub struct Options(HashMap<String, OsString>);

impl Options {
    pub fn parse(args: &[OsString], allowed: &[&str]) -> Result<Options, String> {
        let mut options = HashMap::new();
        let mut args = args.iter();
        while let Some(flag) = args.next() {
            let name = flag.to_string_lossy();
            let name = name.strip_prefix("--").filter(|n| allowed.contains(n));
            let name = name.ok_or_else(|| format!("unexpected argument {flag:?}"))?;
            let value = args
                .next()
                .ok_or_else(|| format!("--{name} needs a value"))?;
            options.insert(name.to_string(), value.clone());
        }
        Ok(Options(options))
    }
    pub fn get(&self, name: &str) -> Option<&OsString> {
        self.0.get(name)
    }
    pub fn require(&self, name: &str) -> Result<&OsString, String> {
        self.get(name)
            .ok_or_else(|| format!("--{name} is required"))
    }
}
