//! Windows registry read helpers for Driver Easy Pro 5.

pub const APP_KEY: &str = "Software\\Driver\\Driver Easy Pro 5";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Driver Easy Pro 5";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Driver Easy Pro 5") },
        RegValue { name: "Version",     value: String::from("v3.3.10") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Driver Easy Pro 5") },
        RegValue { name: "Publisher",       value: String::from("Driver") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Driver Easy Pro 5\\uninstall.exe\"") },
    ]
}
