//! Windows registry read helpers for Waves Vitamin Sonic Enhancer.

pub const APP_KEY: &str = "Software\\Waves\\Waves Vitamin Sonic Enhancer";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Waves Vitamin Sonic Enhancer";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Waves Vitamin Sonic Enhancer") },
        RegValue { name: "Version",     value: String::from("v1.4.12") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Waves Vitamin Sonic Enhancer") },
        RegValue { name: "Publisher",       value: String::from("Waves") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Waves Vitamin Sonic Enhancer\\uninstall.exe\"") },
    ]
}
