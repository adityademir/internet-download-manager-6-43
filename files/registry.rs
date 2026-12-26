//! Windows registry read helpers for Internet Download Manager 6 43.

pub const APP_KEY: &str = "Software\\Internet\\Internet Download Manager 6 43";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Internet Download Manager 6 43";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Internet Download Manager 6 43") },
        RegValue { name: "Version",     value: String::from("v3.4.2") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Internet Download Manager 6 43") },
        RegValue { name: "Publisher",       value: String::from("Internet") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Internet Download Manager 6 43\\uninstall.exe\"") },
    ]
}
