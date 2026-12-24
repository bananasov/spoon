/// Normalizes a Git repository URI to a lowercase `provider/user/repo` key.
///
/// Returns `None` when the URI is not a valid Git repository URI.
#[must_use]
pub fn normalize_repo_uri(uri: &str) -> Option<String> {
    let uri = uri.trim().trim_end_matches('/');
    let uri = strip_git_suffix(uri);

    let (authority, path) = if let Some((_, rest)) = uri.split_once("://") {
        rest.split_once('/')?
    } else {
        // SCP-like syntax: [user@]host:path
        uri.split_once(':')?
    };

    let authority = authority
        .rsplit_once('@')
        .map_or(authority, |(_, host)| host);
    let host = authority
        .split_once(':')
        .map_or(authority, |(host, _port)| host)
        .to_ascii_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(host.as_str());

    let path = path.trim_matches('/');
    if !path.contains('/') {
        return None;
    }

    Some(format!("{host}/{}", path.to_ascii_lowercase()))
}

fn strip_git_suffix(uri: &str) -> &str {
    if uri.len() >= 4
        && uri
            .get(uri.len() - 4..)
            .is_some_and(|suffix| suffix.eq_ignore_ascii_case(".git"))
    {
        &uri[..uri.len() - 4]
    } else {
        uri
    }
}
