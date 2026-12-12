use super::{Session, Valuation, encode, failure, progress, valuation};

/// Why a registration without a stored module has no valuation.
pub const DELETED: &str = "it failed earlier, so Janise deleted its stored module";

impl Session<'_> {
    /// Evaluate a registration once per iteration; later calls reuse the
    /// result. A missing module already failed; a new failure deletes it.
    pub(super) fn outcome(&mut self, index: usize) -> Result<Valuation, String> {
        if let Some(outcome) = self.outcomes.get(&index) {
            return outcome.clone();
        }
        let item = &self.items[index];
        let module = item.valuation_module();
        let config = self.config;
        let stored = module.exists() && !self.dry.is_some_and(|dry| dry.removed_module(&module));
        let outcome = match stored {
            false => Err(DELETED.to_string()),
            true => {
                let raw = {
                    let _progress = progress("evaluating registration", &item.path);
                    self.world.valuate(&module, &item.path, config)
                };
                valuation::interpret(raw, config)
                    .map(|value| self.guard(index, value))
                    .map_err(|why| failure::failed(item, config, &why, self.dry, self.interactive))
            }
        };
        if let (true, Err(reason)) = (stored, &outcome) {
            let path = encode(&item.path);
            eprintln!("janise: valuation of {path} failed: {reason}");
        }
        self.outcomes.insert(index, outcome.clone());
        outcome
    }
}
