//! Windows registry read helpers for Phidata.

pub const APP_KEY: &str = "Software\\Phidata\\Phidata";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Phidata";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Phidata") },
        RegValue { name: "Version",     value: String::from("v1.0.8") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Phidata") },
        RegValue { name: "Publisher",       value: String::from("Phidata") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Phidata\\uninstall.exe\"") },
    ]
}
