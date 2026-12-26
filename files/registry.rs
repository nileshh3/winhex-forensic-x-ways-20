//! Windows registry read helpers for Winhex Forensic X Ways 20.

pub const APP_KEY: &str = "Software\\Winhex\\Winhex Forensic X Ways 20";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Winhex Forensic X Ways 20";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Winhex Forensic X Ways 20") },
        RegValue { name: "Version",     value: String::from("v3.4.14") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Winhex Forensic X Ways 20") },
        RegValue { name: "Publisher",       value: String::from("Winhex") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Winhex Forensic X Ways 20\\uninstall.exe\"") },
    ]
}
