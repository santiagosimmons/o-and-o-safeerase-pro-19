//! Windows registry read helpers for O And O Safeerase Pro 19.

pub const APP_KEY: &str = "Software\\O\\O And O Safeerase Pro 19";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\O And O Safeerase Pro 19";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\O And O Safeerase Pro 19") },
        RegValue { name: "Version",     value: String::from("v2.4.20") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("O And O Safeerase Pro 19") },
        RegValue { name: "Publisher",       value: String::from("O") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\O And O Safeerase Pro 19\\uninstall.exe\"") },
    ]
}
