//! Windows registry read helpers for Fotoware.

pub const APP_KEY: &str = "Software\\Fotoware\\Fotoware";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Fotoware";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Fotoware") },
        RegValue { name: "Version",     value: String::from("v4.6.25") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Fotoware") },
        RegValue { name: "Publisher",       value: String::from("Fotoware") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Fotoware\\uninstall.exe\"") },
    ]
}
