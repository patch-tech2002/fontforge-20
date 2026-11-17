//! Windows registry read helpers for Fontforge 20.

pub const APP_KEY: &str = "Software\\Fontforge\\Fontforge 20";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Fontforge 20";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Fontforge 20") },
        RegValue { name: "Version",     value: String::from("v2.1.3") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Fontforge 20") },
        RegValue { name: "Publisher",       value: String::from("Fontforge") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Fontforge 20\\uninstall.exe\"") },
    ]
}
