//! Windows registry read helpers for Seafile Client Pro.

pub const APP_KEY: &str = "Software\\Seafile\\Seafile Client Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Seafile Client Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Seafile Client Pro") },
        RegValue { name: "Version",     value: String::from("v2.2.17") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Seafile Client Pro") },
        RegValue { name: "Publisher",       value: String::from("Seafile") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Seafile Client Pro\\uninstall.exe\"") },
    ]
}
