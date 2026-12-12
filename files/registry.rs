//! Windows registry read helpers for Bentley Maxsurf.

pub const APP_KEY: &str = "Software\\Bentley\\Bentley Maxsurf";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Bentley Maxsurf";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Bentley Maxsurf") },
        RegValue { name: "Version",     value: String::from("v2.8.4") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Bentley Maxsurf") },
        RegValue { name: "Publisher",       value: String::from("Bentley") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Bentley Maxsurf\\uninstall.exe\"") },
    ]
}
