//! Request body containers, path-segment escaping, and RFC 3986 query-string formatting backed by
//! `tidecurl_utils`.

pub use tidecurl_utils::EncodedBody;
#[cfg(feature = "serde")]
pub(crate) use tidecurl_utils::QueryBuilder;
#[cfg(feature = "serde")]
pub(crate) use tidecurl_utils::http::encode_path_segment as encode_path_with_segment;
