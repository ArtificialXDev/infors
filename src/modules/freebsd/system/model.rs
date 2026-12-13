use crate::modules::sysctl;

/// SMBIOS identifies the machine; bare-metal and most hypervisors expose it.
pub fn get_model() -> Option<String> {
    let maker = sysctl::string("smbios.system.maker");
    let product =
        sysctl::string("smbios.system.product").or_else(|| sysctl::string("smbios.system.version"));

    let model = match (maker, product) {
        (Some(maker), Some(product)) => format!("{maker} {product}"),
        (Some(maker), None) => maker,
        (None, Some(product)) => product,
        (None, None) => return None,
    };

    let cleaned = model.split_whitespace().collect::<Vec<_>>().join(" ");
    if cleaned.is_empty() {
        None
    } else {
        Some(cleaned)
    }
}
