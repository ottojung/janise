use super::{Raw, Session, Valuation, encode, exhaust, valuation};

impl Session<'_> {
    /// Evaluate a registration once per iteration; later calls reuse the result.
    pub(super) fn outcome(&mut self, index: usize) -> Result<Valuation, String> {
        if let Some(outcome) = self.outcomes.get(&index) {
            return outcome.clone();
        }
        let item = &self.items[index];
        let module = item.valuation_module();
        let config = self.config;
        let outcome = match module.exists() {
            false => Err(format!("{} is missing", module.display())),
            true => match self.world.valuate(&module, &item.path, config) {
                Raw::Output(output) => valuation::parse(&output),
                Raw::Failed(reason) => Err(reason),
                Raw::Exhausted => Err(exhaust::exhausted(item, config)),
            },
        };
        if let Err(reason) = &outcome {
            let path = encode(&item.path);
            eprintln!("janise: valuation of {path} failed: {reason}");
        }
        self.outcomes.insert(index, outcome.clone());
        outcome
    }
}
