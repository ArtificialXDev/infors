use std::env;
use std::time::Duration;

use crate::modules::{cmd, sysctl};

pub fn get_titles(fqdn: bool) -> (String, String) {
    let user = env::var("USER")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "unknown".to_string());

    (user, hostname(fqdn))
}

fn hostname(fqdn: bool) -> String {
    if fqdn
        && let Some(value) = cmd::run("hostname", &["-f"], Duration::from_millis(600))
        && !value.is_empty()
    {
        return value;
    }

    sysctl::uname_hostname().unwrap_or_else(|| "localhost".to_string())
}
