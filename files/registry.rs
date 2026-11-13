//! Windows registry read helpers for Balenaetcher Pro.

pub const APP_KEY: &str = "Software\\Balenaetcher\\Balenaetcher Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Balenaetcher Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Balenaetcher Pro") },
        RegValue { name: "Version",     value: String::from("v3.8.16") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Balenaetcher Pro") },
        RegValue { name: "Publisher",       value: String::from("Balenaetcher") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Balenaetcher Pro\\uninstall.exe\"") },
    ]
}
