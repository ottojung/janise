use super::{OsString, absolute, allowed};
use std::{collections::HashMap, path::PathBuf};

pub struct Arguments {
    pub path: PathBuf,
    pub module: Option<PathBuf>,
    pub raw: bool,
    pub options: HashMap<String, OsString>,
}

impl Arguments {
    pub fn parse(args: &[OsString]) -> Result<Self, String> {
        let mut args = args.iter().peekable();
        let mut path = args
            .next_if(|a| !a.to_string_lossy().starts_with('-'))
            .cloned();
        let mut options = HashMap::new();
        let mut raw = false;
        while let Some(flag) = args.next() {
            let name = flag.to_str().ok_or("invalid argument")?;
            if name == "--raw" && !raw {
                raw = true;
                continue;
            }
            let value = || format!("{flag:?} needs a value");
            let v = args.next().ok_or_else(value)?.clone();
            if name == "--path" && path.is_none() {
                path = Some(v);
                continue;
            }
            if !allowed(name) || options.insert(name.to_owned(), v).is_some() {
                return Err(format!("unexpected or duplicate argument {flag:?}"));
            }
        }
        let module = options
            .remove("--module")
            .as_ref()
            .map(absolute)
            .transpose()?;
        if raw && module.is_none() {
            return Err("--raw requires --module".into());
        }
        Ok(Self {
            path: absolute(&path.ok_or("provide PATH or --path PATH")?)?,
            module,
            raw,
            options,
        })
    }
}
