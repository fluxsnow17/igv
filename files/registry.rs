//! Windows registry read helpers for Igv.

pub const APP_KEY: &str = "Software\\Igv\\Igv";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Igv";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Igv") },
        RegValue { name: "Version",     value: String::from("v2.8.17") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Igv") },
        RegValue { name: "Publisher",       value: String::from("Igv") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Igv\\uninstall.exe\"") },
    ]
}
