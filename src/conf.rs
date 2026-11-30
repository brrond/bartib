use std::path::PathBuf;

use chrono::Duration;
use serde::{Deserialize, Serialize};

pub static FORMAT_MINUTE_PRECISION_DATETIME: &str = "%F %R";
pub static FORMAT_SECOND_PRECISION_DATETIME: &str = "%F %T";

#[cfg(not(feature = "second-precision"))]
pub static FORMAT_DATETIME: &str = FORMAT_MINUTE_PRECISION_DATETIME;
#[cfg(feature = "second-precision")]
pub static FORMAT_DATETIME: &str = FORMAT_SECOND_PRECISION_DATETIME;

#[cfg(not(feature = "second-precision"))]
pub static FORMAT_TIME: &str = "%R";
#[cfg(feature = "second-precision")]
pub static FORMAT_TIME: &str = "%T";

pub static FORMAT_DATE: &str = "%F";
pub static DEFAULT_WIDTH: usize = usize::MAX;
pub static REPORT_INDENTATION: usize = 4;

#[derive(Debug)]
pub struct ProcessConfig {
    pub round: Option<Duration>,
}

#[derive(Serialize, Deserialize)]
pub struct JiraConfig {
    pub jira_server: String,
    pub jira_user: String,
    pub jira_token: String,
}

#[derive(Serialize, Deserialize)]
pub struct Config {
    pub file: String,
    pub jira: Option<JiraConfig>,
}

pub fn get_default_config() -> PathBuf {
    let option_config_dir = dirs::config_dir();
    if option_config_dir.is_none() {
        panic!("Can't obtain a path to config directory.");
    }
    let mut config_dir = option_config_dir.unwrap();
    config_dir.push("bartib");
    config_dir.push("config.json");
    config_dir
}

pub fn ensure_jira_config(config: &Config) {
    if config.jira.is_none() {
        panic!("To use Jira integration, Jira configuration (jira_config) must be set in config.");
    }
}
