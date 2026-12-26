//! Windows registry read helpers for Less Annoying Crm Desktop.

pub const APP_KEY: &str = "Software\\Less\\Less Annoying Crm Desktop";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Less Annoying Crm Desktop";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Less Annoying Crm Desktop") },
        RegValue { name: "Version",     value: String::from("v3.7.18") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Less Annoying Crm Desktop") },
        RegValue { name: "Publisher",       value: String::from("Less") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Less Annoying Crm Desktop\\uninstall.exe\"") },
    ]
}
