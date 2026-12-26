//! Windows registry read helpers for Ultradefrag Enterprise.

pub const APP_KEY: &str = "Software\\Ultradefrag\\Ultradefrag Enterprise";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ultradefrag Enterprise";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ultradefrag Enterprise") },
        RegValue { name: "Version",     value: String::from("v1.3.21") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ultradefrag Enterprise") },
        RegValue { name: "Publisher",       value: String::from("Ultradefrag") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ultradefrag Enterprise\\uninstall.exe\"") },
    ]
}
