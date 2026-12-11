//! Windows registry read helpers for Zed.

pub const APP_KEY: &str = "Software\\Zed\\Zed";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Zed";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Zed") },
        RegValue { name: "Version",     value: String::from("v1.1.14") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Zed") },
        RegValue { name: "Publisher",       value: String::from("Zed") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Zed\\uninstall.exe\"") },
    ]
}
