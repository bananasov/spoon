/// A bucket known to Scoop.
#[derive(Debug, Clone, Copy)]
pub struct KnownBucket {
    pub name: &'static str,
    pub repo: &'static str,
}

/// Known Scoop buckets in the same order as Scoop's `buckets.json`.
pub const KNOWN_BUCKETS: &[KnownBucket] = &[
    KnownBucket {
        name: "main",
        repo: "https://github.com/ScoopInstaller/Main",
    },
    KnownBucket {
        name: "extras",
        repo: "https://github.com/ScoopInstaller/Extras",
    },
    KnownBucket {
        name: "versions",
        repo: "https://github.com/ScoopInstaller/Versions",
    },
    KnownBucket {
        name: "nirsoft",
        repo: "https://github.com/ScoopInstaller/Nirsoft",
    },
    KnownBucket {
        name: "sysinternals",
        repo: "https://github.com/ScoopInstaller/Sysinternals",
    },
    KnownBucket {
        name: "php",
        repo: "https://github.com/ScoopInstaller/PHP",
    },
    KnownBucket {
        name: "nerd-fonts",
        repo: "https://github.com/matthewjberger/scoop-nerd-fonts",
    },
    KnownBucket {
        name: "nonportable",
        repo: "https://github.com/ScoopInstaller/Nonportable",
    },
    KnownBucket {
        name: "java",
        repo: "https://github.com/ScoopInstaller/Java",
    },
    KnownBucket {
        name: "games",
        repo: "https://github.com/ScoopInstaller/Games",
    },
];

/// Returns the repository URL for a known bucket.
///
/// Lookup is case-insensitive to match PowerShell property access.
#[must_use]
pub fn known_bucket_repo(name: &str) -> Option<&'static str> {
    KNOWN_BUCKETS
        .iter()
        .find(|bucket| bucket.name.eq_ignore_ascii_case(name))
        .map(|bucket| bucket.repo)
}

/// Returns known bucket names in Scoop's `buckets.json` order.
pub fn known_buckets() -> impl Iterator<Item = &'static str> {
    KNOWN_BUCKETS.iter().map(|bucket| bucket.name)
}

/// Returns `true` when the name matches a known bucket.
#[must_use]
pub fn is_known_bucket(name: &str) -> bool {
    known_bucket_repo(name).is_some()
}
