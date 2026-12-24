use clap::{Args, Subcommand};

/// Manage Scoop buckets
#[derive(Debug, Clone, Args)]
pub struct BucketArgs {
    #[clap(subcommand)]
    pub command: BucketCommand,
}

#[derive(Debug, Clone, Subcommand)]
pub enum BucketCommand {
    /// Add a bucket
    Add(BucketAddArgs),
    /// List all buckets
    List,
    /// List all known buckets
    Known,
    /// Remove a bucket
    Rm(BucketRmArgs),
}

#[derive(Debug, Clone, Args)]
pub struct BucketAddArgs {
    /// Name of the bucket
    pub name: String,
    /// Repository URL of the bucket
    pub repo: Option<String>,
}

#[derive(Debug, Clone, Args)]
pub struct BucketRmArgs {
    /// Names of the buckets to remove
    #[clap(required = true)]
    pub names: Vec<String>,
}
