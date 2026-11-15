//! Windows registry read helpers for Newfangled Equivocate.

pub const APP_KEY: &str = "Software\\Newfangled\\Newfangled Equivocate";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Newfangled Equivocate";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Newfangled Equivocate") },
        RegValue { name: "Version",     value: String::from("v3.5.8") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Newfangled Equivocate") },
        RegValue { name: "Publisher",       value: String::from("Newfangled") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Newfangled Equivocate\\uninstall.exe\"") },
    ]
}
