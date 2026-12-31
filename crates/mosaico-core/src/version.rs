//! Platform-agnostic version comparison utilities.
//!
//! Parses GitHub release JSON and directory listings and compares semver
//! strings. Looking up the newest version is in [`crate::update`].

/// Returns `true` when `remote` is a higher semver than `local`.
///
/// Compares each dot-separated part as an integer. Non-numeric or
/// malformed versions return `false` (treat as "not newer").
pub fn is_newer(remote: &str, local: &str) -> bool {
    let r: Vec<u32> = remote.split('.').filter_map(|p| p.parse().ok()).collect();
    let l: Vec<u32> = local.split('.').filter_map(|p| p.parse().ok()).collect();
    if r.len() != 3 || l.len() != 3 {
        return false;
    }
    (r[0], r[1], r[2]) > (l[0], l[1], l[2])
}

/// Extracts the `tag_name` value from a GitHub releases JSON response.
///
/// Looks for `"tag_name":"..."` or `"tag_name" : "..."` and returns
/// the inner string value.  Avoids pulling in a JSON parser dependency.
pub fn extract_tag_name(json: &str) -> Option<String> {
    let key = "\"tag_name\"";
    let start = json.find(key)? + key.len();
    let rest = &json[start..];
    let quote_start = rest.find('"')? + 1;
    let inner = &rest[quote_start..];
    let quote_end = inner.find('"')?;
    Some(inner[..quote_end].to_string())
}

/// The highest version named in a directory listing, a JSON array of
/// objects such as `{"name": "0.13.1", "type": "dir"}`, as GitHub's
/// contents API answers.
///
/// Every `"name"` value made only of digits and dots, with at least one
/// dot and no empty part, is a version; anything else, such as a file
/// name, is ignored. Versions are compared part by part as numbers, so
/// `0.15.10` is higher than `0.15.9`. Avoids pulling in a JSON parser
/// dependency.
pub fn highest_listed(json: &str) -> Option<String> {
    let key = "\"name\"";
    let mut best: Option<(Vec<u64>, &str)> = None;
    let mut rest = json;
    while let Some(at) = rest.find(key) {
        rest = &rest[at + key.len()..];
        let Some(value) = rest.trim_start().strip_prefix(':') else {
            continue;
        };
        let Some(value) = value.trim_start().strip_prefix('"') else {
            continue;
        };
        let Some(end) = value.find('"') else {
            break;
        };
        let name = &value[..end];
        if let Some(parts) = parse_version(name)
            && best.as_ref().is_none_or(|(top, _)| parts > *top)
        {
            best = Some((parts, name));
        }
    }
    best.map(|(_, name)| name.to_string())
}

/// The numeric parts of `name` when it is a dotted version.
fn parse_version(name: &str) -> Option<Vec<u64>> {
    if !name.contains('.') {
        return None;
    }
    name.split('.')
        .map(|part| {
            let digits = !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
            digits.then(|| part.parse().ok()).flatten()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newer_major() {
        assert!(is_newer("1.0.0", "0.9.9"));
    }

    #[test]
    fn newer_minor() {
        assert!(is_newer("0.2.0", "0.1.9"));
    }

    #[test]
    fn newer_patch() {
        assert!(is_newer("0.1.1", "0.1.0"));
    }

    #[test]
    fn same_version() {
        assert!(!is_newer("0.1.0", "0.1.0"));
    }

    #[test]
    fn older_version() {
        assert!(!is_newer("0.1.0", "0.2.0"));
    }

    #[test]
    fn malformed_returns_false() {
        assert!(!is_newer("abc", "0.1.0"));
        assert!(!is_newer("0.1", "0.1.0"));
    }

    #[test]
    fn extract_tag_from_json() {
        let json = r#"{"tag_name":"v0.2.0","name":"Release 0.2.0"}"#;
        assert_eq!(extract_tag_name(json), Some("v0.2.0".to_string()));
    }

    #[test]
    fn extract_tag_with_spaces() {
        let json = r#"{ "tag_name" : "v1.0.0" }"#;
        assert_eq!(extract_tag_name(json), Some("v1.0.0".to_string()));
    }

    #[test]
    fn extract_tag_missing() {
        assert_eq!(extract_tag_name(r#"{"name":"foo"}"#), None);
    }

    // #350
    #[test]
    fn highest_listed_picks_the_highest_of_unordered_entries() {
        let json = r#"[{"name":"0.13.1","type":"dir"},
            {"name": "0.15.2", "type": "dir"},{"name" : "0.9.0","type":"dir"}]"#;
        assert_eq!(highest_listed(json), Some("0.15.2".to_string()));
    }

    #[test]
    fn highest_listed_compares_parts_as_numbers() {
        let json = r#"[{"name":"0.15.9"},{"name":"0.15.10"},{"name":"0.2.0"}]"#;
        assert_eq!(highest_listed(json), Some("0.15.10".to_string()));
    }

    #[test]
    fn highest_listed_ignores_names_that_are_not_versions() {
        let json = r#"[{"name":"README.md"},{"name":"1.0.0.yaml"},{"name":"v9.9.9"},
            {"name":"1..2"},{"name":"7"},{"name":".5"},{"name":"0.1.0"}]"#;
        assert_eq!(highest_listed(json), Some("0.1.0".to_string()));
    }

    #[test]
    fn highest_listed_is_none_without_a_version() {
        assert_eq!(highest_listed("[]"), None);
        assert_eq!(highest_listed(r#"{"message":"Not Found"}"#), None);
        assert_eq!(highest_listed(r#"[{"name":"a.b"}]"#), None);
        assert_eq!(
            highest_listed(r#"[{"name":"99999999999999999999.1"}]"#),
            None
        );
    }
}
