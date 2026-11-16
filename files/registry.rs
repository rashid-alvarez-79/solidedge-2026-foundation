//! Windows registry read helpers for Solidedge 2026 Foundation.

pub const APP_KEY: &str = "Software\\Solidedge\\Solidedge 2026 Foundation";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Solidedge 2026 Foundation";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Solidedge 2026 Foundation") },
        RegValue { name: "Version",     value: String::from("v2.4.10") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Solidedge 2026 Foundation") },
        RegValue { name: "Publisher",       value: String::from("Solidedge") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Solidedge 2026 Foundation\\uninstall.exe\"") },
    ]
}
