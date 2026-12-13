//! Windows registry read helpers for Performance Samples Adventure Brass.

pub const APP_KEY: &str = "Software\\Performance\\Performance Samples Adventure Brass";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Performance Samples Adventure Brass";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Performance Samples Adventure Brass") },
        RegValue { name: "Version",     value: String::from("v4.0.22") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Performance Samples Adventure Brass") },
        RegValue { name: "Publisher",       value: String::from("Performance") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Performance Samples Adventure Brass\\uninstall.exe\"") },
    ]
}
