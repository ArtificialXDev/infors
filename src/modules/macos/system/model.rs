use crate::modules::sysctl;

/// The Apple model identifier, e.g. `MacBookPro18,3`.
pub fn get_model() -> Option<String> {
    sysctl::string("hw.model")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_is_present_or_absent_but_never_empty() {
        if let Some(model) = get_model() {
            assert!(!model.trim().is_empty());
        }
    }
}
