use super::{Valuation, encode};
use std::path::Path;

/// Explain an effective valuation to an item's owner.
pub fn describe(source: Option<(&Path, &Valuation)>) -> String {
    let Some((registration, valuation)) = source else {
        return "No registered valuation applies to it, so its permanent loss is UNKNOWN \
                and its recovery time unknown."
            .into();
    };
    let from = format!("The valuation registered for {}", encode(registration));
    match valuation {
        Valuation::Infinite { .. } => format!("{from} is infinite."),
        Valuation::Finite(finite) => {
            let recovery = match finite.recovery_seconds {
                Some(seconds) => format!("{seconds} seconds"),
                None => "an unknown time".into(),
            };
            let text = finite.text.as_deref().unwrap_or("");
            format!(
                "{from} expects {} permanent loss and recovery in {recovery}. {text}",
                finite.permanent_loss.name()
            )
        }
    }
}

/// LOW only for no permanent loss and recovery within one hour.
pub fn urgency(valuation: &Valuation) -> &'static str {
    match valuation {
        Valuation::Finite(finite)
            if finite.permanent_loss == super::Loss::None
                && finite.recovery_seconds.is_some_and(|s| s <= 3600.0) =>
        {
            "LOW"
        }
        _ => "HIGH",
    }
}
