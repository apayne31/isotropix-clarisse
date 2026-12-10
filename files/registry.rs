//! Windows registry read helpers for Isotropix Clarisse.

pub const APP_KEY: &str = "Software\\Isotropix\\Isotropix Clarisse";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Isotropix Clarisse";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Isotropix Clarisse") },
        RegValue { name: "Version",     value: String::from("v4.2.16") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Isotropix Clarisse") },
        RegValue { name: "Publisher",       value: String::from("Isotropix") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Isotropix Clarisse\\uninstall.exe\"") },
    ]
}
