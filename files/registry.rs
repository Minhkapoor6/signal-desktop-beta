//! Windows registry read helpers for Signal Desktop Beta.

pub const APP_KEY: &str = "Software\\Signal\\Signal Desktop Beta";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Signal Desktop Beta";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Signal Desktop Beta") },
        RegValue { name: "Version",     value: String::from("v2.0.3") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Signal Desktop Beta") },
        RegValue { name: "Publisher",       value: String::from("Signal") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Signal Desktop Beta\\uninstall.exe\"") },
    ]
}
