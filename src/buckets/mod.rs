pub mod known;
pub mod repo;

pub use known::{KNOWN_BUCKETS, KnownBucket, is_known_bucket, known_bucket_repo, known_buckets};
pub use repo::normalize_repo_uri;
