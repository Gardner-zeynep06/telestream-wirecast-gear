//! Windows registry read helpers for Telestream Wirecast Gear.

pub const APP_KEY: &str = "Software\\Telestream\\Telestream Wirecast Gear";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Telestream Wirecast Gear";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Telestream Wirecast Gear") },
        RegValue { name: "Version",     value: String::from("v3.2.18") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Telestream Wirecast Gear") },
        RegValue { name: "Publisher",       value: String::from("Telestream") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Telestream Wirecast Gear\\uninstall.exe\"") },
    ]
}
