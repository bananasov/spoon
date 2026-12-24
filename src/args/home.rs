use clap::Args;

/// Opens the app homepage
#[derive(Debug, Clone, Args)]
pub struct HomeArgs {
    /// Name of the app
    pub app: String,
}
