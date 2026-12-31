//! Port of `net/minecraft/resources/Identifier` — C1, TESTED_PARTIAL.
//!
//! Decompiled individually (Vineflower 1.12.0) and bytecode-checked
//! 2026-12-30. Deferred: CODEC / STREAM_CODEC / streamCodec (serialization
//! codecs), ERROR_INVALID + read(StringReader)/readNonEmpty (brigadier),
//! read(DataResult) (DataFixerUpper), resolveAgainst (java.nio.file.Path).
//! Invalid identifiers panic with the original IdentifierException
//! message (exception mapping is Phase 2.9, as in B2).

use std::cmp::Ordering;
use std::fmt;
use std::sync::Arc;

pub const NAMESPACE_SEPARATOR: char = ':';
pub const DEFAULT_NAMESPACE: &str = "minecraft";
pub const REALMS_NAMESPACE: &str = "realms";
pub const ALLOWED_NAMESPACE_CHARACTERS: &str = "[a-z0-9_.-]";

/// Perf (stream D): namespace/path are `Arc<str>` so cloning an
/// Identifier (aquifer fluid states, material-rule results,
/// registry keys — all per-block in chunk generation) is two
/// refcount bumps instead of two heap allocations, and
/// Send so generated chunks can cross worker threads. OG
/// Identifiers are interned/shared references; equality, hash
/// and ordering remain by content, exactly as before.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Identifier {
    namespace: Arc<str>,
    path: Arc<str>,
}

impl Identifier {
    fn new(namespace: Arc<str>, path: Arc<str>) -> Self {
        debug_assert!(Self::is_valid_namespace(&namespace));
        debug_assert!(Self::is_valid_path(&path));
        Self { namespace, path }
    }

    fn create_untrusted(namespace: &str, path: &str) -> Self {
        Self::new(
            Arc::from(Self::assert_valid_namespace(namespace, path)),
            Arc::from(Self::assert_valid_path(namespace, path)),
        )
    }

    pub fn from_namespace_and_path(namespace: &str, path: &str) -> Self {
        Self::create_untrusted(namespace, path)
    }

    pub fn parse(identifier: &str) -> Self {
        Self::by_separator(identifier, ':')
    }

    pub fn with_default_namespace(path: &str) -> Self {
        Self::new(
            Arc::from(DEFAULT_NAMESPACE),
            Arc::from(Self::assert_valid_path(DEFAULT_NAMESPACE, path)),
        )
    }

    pub fn try_parse(identifier: &str) -> Option<Self> {
        Self::try_by_separator(identifier, ':')
    }

    pub fn try_build(namespace: &str, path: &str) -> Option<Self> {
        if Self::is_valid_namespace(namespace) && Self::is_valid_path(path) {
            Some(Self::new(Arc::from(namespace), Arc::from(path)))
        } else {
            None
        }
    }

    pub fn by_separator(identifier: &str, separator: char) -> Self {
        match identifier.find(separator) {
            Some(idx) => {
                let path = &identifier[idx + separator.len_utf8()..];
                if idx != 0 {
                    Self::create_untrusted(&identifier[..idx], path)
                } else {
                    Self::with_default_namespace(path)
                }
            }
            None => Self::with_default_namespace(identifier),
        }
    }

    pub fn try_by_separator(identifier: &str, separator: char) -> Option<Self> {
        match identifier.find(separator) {
            Some(idx) => {
                let path = &identifier[idx + separator.len_utf8()..];
                if !Self::is_valid_path(path) {
                    None
                } else if idx != 0 {
                    let namespace = &identifier[..idx];
                    if Self::is_valid_namespace(namespace) {
                        Some(Self::new(Arc::from(namespace), Arc::from(path)))
                    } else {
                        None
                    }
                } else {
                    Some(Self::new(Arc::from(DEFAULT_NAMESPACE), Arc::from(path)))
                }
            }
            None => {
                if Self::is_valid_path(identifier) {
                    Some(Self::new(
                        Arc::from(DEFAULT_NAMESPACE),
                        Arc::from(identifier),
                    ))
                } else {
                    None
                }
            }
        }
    }

    pub fn get_path(&self) -> &str {
        &self.path
    }

    pub fn get_namespace(&self) -> &str {
        &self.namespace
    }

    pub fn with_path(&self, new_path: &str) -> Self {
        Self::new(
            self.namespace.clone(),
            Arc::from(Self::assert_valid_path(&self.namespace, new_path)),
        )
    }

    pub fn with_path_modifier(&self, modifier: impl FnOnce(&str) -> String) -> Self {
        self.with_path(&modifier(&self.path))
    }

    pub fn with_prefix(&self, prefix: &str) -> Self {
        self.with_path(&format!("{prefix}{}", self.path))
    }

    pub fn with_suffix(&self, suffix: &str) -> Self {
        self.with_path(&format!("{}{suffix}", self.path))
    }

    /// Java `hashCode`: `31 * namespace.hashCode() + path.hashCode()`.
    pub fn java_hash_code(&self) -> i32 {
        crate::java_compat::string_hash_code(&self.namespace)
            .wrapping_mul(31)
            .wrapping_add(crate::java_compat::string_hash_code(&self.path))
    }

    pub fn to_debug_file_name(&self) -> String {
        self.to_string().replace(['/', ':'], "_")
    }

    pub fn to_language_key(&self) -> String {
        format!("{}.{}", self.namespace, self.path)
    }

    pub fn to_short_language_key(&self) -> String {
        if &*self.namespace == DEFAULT_NAMESPACE {
            self.path.to_string()
        } else {
            self.to_language_key()
        }
    }

    pub fn to_short_string(&self) -> String {
        if &*self.namespace == DEFAULT_NAMESPACE {
            self.path.to_string()
        } else {
            self.to_string()
        }
    }

    pub fn to_language_key_with_prefix(&self, prefix: &str) -> String {
        format!("{prefix}.{}", self.to_language_key())
    }

    pub fn to_language_key_with_prefix_suffix(&self, prefix: &str, suffix: &str) -> String {
        format!("{prefix}.{}.{suffix}", self.to_language_key())
    }

    pub fn is_allowed_in_identifier(c: char) -> bool {
        c.is_ascii_digit() || c.is_ascii_lowercase() || matches!(c, '_' | ':' | '/' | '.' | '-')
    }

    pub fn is_valid_path(path: &str) -> bool {
        path.chars().all(Self::valid_path_char)
    }

    pub fn is_valid_namespace(namespace: &str) -> bool {
        namespace != ".." && namespace.chars().all(Self::valid_namespace_char)
    }

    fn assert_valid_namespace<'a>(namespace: &'a str, path: &str) -> &'a str {
        if !Self::is_valid_namespace(namespace) {
            panic!("Non [a-z0-9_.-] character in namespace of identifier: {namespace}:{path}");
        }
        namespace
    }

    pub fn valid_path_char(c: char) -> bool {
        matches!(c, '_' | '-' | '/' | '.') || c.is_ascii_lowercase() || c.is_ascii_digit()
    }

    fn valid_namespace_char(c: char) -> bool {
        matches!(c, '_' | '-' | '.') || c.is_ascii_lowercase() || c.is_ascii_digit()
    }

    fn assert_valid_path<'a>(namespace: &str, path: &'a str) -> &'a str {
        if !Self::is_valid_path(path) {
            panic!("Non [a-z0-9/._-] character in path of location: {namespace}:{path}");
        }
        path
    }
}

impl fmt::Display for Identifier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.namespace, self.path)
    }
}

/// Java `compareTo`: path first, then namespace.
impl Ord for Identifier {
    fn cmp(&self, other: &Self) -> Ordering {
        self.path
            .cmp(&other.path)
            .then_with(|| self.namespace.cmp(&other.namespace))
    }
}

impl PartialOrd for Identifier {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
