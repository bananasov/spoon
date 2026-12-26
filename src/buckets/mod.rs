pub mod known;
pub mod list;
mod local;
pub mod ops;
pub mod repo;

pub use known::{KNOWN_BUCKETS, KnownBucket, is_known_bucket, known_bucket_repo, known_buckets};
pub use list::{BucketInfo, list_buckets};
pub use local::local_buckets;
pub use ops::{AddOutcome, add_bucket, rm_bucket};
pub use repo::normalize_repo_uri;
