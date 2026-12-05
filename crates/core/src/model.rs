use serde::{Deserialize, Serialize};

/// A box catalog: every version and provider artifact published for `name`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Catalog {
    /// The `org/box` name, which must match the file path below `data/`.
    pub name: String,
    /// The one-line description listed in the index.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    /// The published versions.
    pub versions: Vec<Version>,
}

/// One released box version and the provider artifacts that serve it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Version {
    /// The `Gem::Version` string, such as `1.2.0`.
    pub version: String,
    /// The provider artifacts for this version.
    pub providers: Vec<Provider>,
}

/// One downloadable artifact for a version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Provider {
    /// The provider name, such as `virtualbox`.
    pub name: String,
    /// The absolute `http` or `https` download URL.
    pub url: String,
    /// The hex digest of the box, checked against `checksum_type`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub checksum: String,
    /// The digest algorithm: `md5`, `sha1`, `sha256`, `sha384`, or `sha512`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub checksum_type: String,
    /// The architecture the artifact targets; empty for a legacy single-arch box.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub architecture: String,
    /// Whether this is the default architecture for the provider.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_architecture: Option<bool>,
}

#[cfg(test)]
mod tests {
    use super::Catalog;

    #[test]
    fn parses_document_without_optional_fields() {
        let catalog: Catalog = serde_json::from_str(
            r#"{"name":"acme/base","versions":[{"version":"1.0.0","providers":[{"name":"virtualbox","url":"https://example.com/x.box"}]}]}"#,
        )
        .expect("optional fields are omitted");

        let provider = &catalog.versions[0].providers[0];
        assert!(catalog.description.is_empty());
        assert!(provider.checksum.is_empty());
        assert!(provider.checksum_type.is_empty());
        assert!(provider.architecture.is_empty());
        assert_eq!(provider.default_architecture, None);
    }

    #[test]
    fn rejects_unknown_fields() {
        let result =
            serde_json::from_str::<Catalog>(r#"{"name":"acme/base","versions":[],"extra":1}"#);
        assert!(result.is_err());
    }

    #[test]
    fn serialization_omits_empty_optional_fields() {
        let catalog = Catalog {
            name: "acme/base".to_string(),
            description: String::new(),
            versions: vec![],
        };

        assert_eq!(
            serde_json::to_string(&catalog).unwrap(),
            r#"{"name":"acme/base","versions":[]}"#
        );
    }
}
