//! Windows registry read helpers for Expandrive 7.

pub const APP_KEY: &str = "Software\\Expandrive\\Expandrive 7";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Expandrive 7";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Expandrive 7") },
        RegValue { name: "Version",     value: String::from("v2.5.21") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Expandrive 7") },
        RegValue { name: "Publisher",       value: String::from("Expandrive") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Expandrive 7\\uninstall.exe\"") },
    ]
}
