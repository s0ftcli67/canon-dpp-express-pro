//! Windows registry read helpers for Canon Dpp Express Pro.

pub const APP_KEY: &str = "Software\\Canon\\Canon Dpp Express Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Canon Dpp Express Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Canon Dpp Express Pro") },
        RegValue { name: "Version",     value: String::from("v4.4.15") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Canon Dpp Express Pro") },
        RegValue { name: "Publisher",       value: String::from("Canon") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Canon Dpp Express Pro\\uninstall.exe\"") },
    ]
}
