use clap::Args;

/// Get or set configuration values
#[derive(Debug, Clone, Args)]
pub struct ConfigArgs {
    /// Name of the configuration setting, or `rm` to remove a setting
    pub name: Option<String>,
    /// Value of the configuration setting
    pub value: Option<String>,
}
