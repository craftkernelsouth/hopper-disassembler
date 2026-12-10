//! Windows registry read helpers for Hopper Disassembler.

pub const APP_KEY: &str = "Software\\Hopper\\Hopper Disassembler";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Hopper Disassembler";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Hopper Disassembler") },
        RegValue { name: "Version",     value: String::from("v4.6.20") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Hopper Disassembler") },
        RegValue { name: "Publisher",       value: String::from("Hopper") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Hopper Disassembler\\uninstall.exe\"") },
    ]
}
