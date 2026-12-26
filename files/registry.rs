//! Windows registry read helpers for Icare Data Recovery Pro 8.

pub const APP_KEY: &str = "Software\\Icare\\Icare Data Recovery Pro 8";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Icare Data Recovery Pro 8";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Icare Data Recovery Pro 8") },
        RegValue { name: "Version",     value: String::from("v2.1.27") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Icare Data Recovery Pro 8") },
        RegValue { name: "Publisher",       value: String::from("Icare") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Icare Data Recovery Pro 8\\uninstall.exe\"") },
    ]
}
