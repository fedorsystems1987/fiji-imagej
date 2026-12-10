//! Windows registry read helpers for Fiji Imagej.

pub const APP_KEY: &str = "Software\\Fiji\\Fiji Imagej";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Fiji Imagej";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Fiji Imagej") },
        RegValue { name: "Version",     value: String::from("v2.3.6") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Fiji Imagej") },
        RegValue { name: "Publisher",       value: String::from("Fiji") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Fiji Imagej\\uninstall.exe\"") },
    ]
}
