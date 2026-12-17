//! Pluggable JSON codec seam and Variational Omni REST response decoders.

#[cfg(feature = "serde")]
use std::vec::Vec;

#[cfg(feature = "serde")]
use serde::{Serialize, de::DeserializeOwned};
#[cfg(feature = "serde")]
use varcurl_types::{Utf8Bytes, error::ErrorBody};

#[cfg(feature = "serde")]
use crate::error::{ApiErrorResponse, DecodeError, EncodeError, HttpStatusError, JsonError};

/// Pluggable JSON serialization / deserialization seam used across `varcurl-proto`.
#[cfg(feature = "serde")]
#[cfg_attr(
  docsrs,
  doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
)]
pub trait JsonCodec {
  /// Encodes `value` into compact UTF-8 JSON bytes.
  fn encode_vec<T: Serialize + ?Sized>(&self, value: &T) -> Result<Vec<u8>, EncodeError>;

  /// Decodes a value of type `T` from UTF-8 JSON bytes.
  fn decode_slice<T: DeserializeOwned>(&self, bytes: &[u8]) -> Result<T, DecodeError>;
}

/// Default [`JsonCodec`] backed by `serde_json` (`no_std + alloc` and `std` compatible).
#[cfg(feature = "serde")]
#[cfg_attr(
  docsrs,
  doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
)]
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
pub struct SerdeJson;

#[cfg(feature = "serde")]
impl JsonCodec for SerdeJson {
  #[inline]
  fn encode_vec<T: Serialize + ?Sized>(&self, value: &T) -> Result<Vec<u8>, EncodeError> {
    serde_json::to_vec(value).map_err(|err| EncodeError::Json(JsonError::from(err)))
  }

  #[inline]
  fn decode_slice<T: DeserializeOwned>(&self, bytes: &[u8]) -> Result<T, DecodeError> {
    serde_json::from_slice(bytes).map_err(|err| DecodeError::Json(JsonError::from(err)))
  }
}

/// Crate-wide default [`JsonCodec`] alias.
#[cfg(feature = "serde")]
#[cfg_attr(
  docsrs,
  doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
)]
pub type DefaultJsonCodec = SerdeJson;

#[cfg(feature = "serde")]
#[inline]
const fn is_success_status(status: u16) -> bool {
  status >= 200 && status < 300
}

#[cfg(feature = "serde")]
#[inline]
fn trim_ascii_whitespace(mut bytes: &[u8]) -> &[u8] {
  while let Some((&first, rest)) = bytes.split_first() {
    if first.is_ascii_whitespace() {
      bytes = rest;
    } else {
      break;
    }
  }
  while let Some((&last, rest)) = bytes.split_last() {
    if last.is_ascii_whitespace() {
      bytes = rest;
    } else {
      break;
    }
  }
  bytes
}

#[cfg(feature = "serde")]
fn decode_non_2xx_error<C: JsonCodec>(codec: &C, status: u16, body: &[u8]) -> DecodeError {
  let trimmed = trim_ascii_whitespace(body);
  if !trimmed.is_empty()
    && trimmed[0] == b'{'
    && let Ok(err_body) = codec.decode_slice::<ErrorBody>(trimmed)
  {
    return DecodeError::Api(ApiErrorResponse::new(status, err_body));
  }
  DecodeError::HttpStatus(HttpStatusError::from_bytes(status, body))
}

/// Decodes a Variational Omni JSON response for any 2xx status (`200 OK` or `202 Accepted` on
/// `POST /v1/orders`).
///
/// Non-2xx responses carrying a structured Variational `ErrorBody` JSON envelope decode into
/// [`DecodeError::Api`]; empty, HTML, or unrecognized non-2xx payloads fall back to
/// [`DecodeError::HttpStatus`].
#[cfg(feature = "serde")]
#[cfg_attr(
  docsrs,
  doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
)]
pub fn decode_omni_response<C: JsonCodec, T: DeserializeOwned>(
  codec: &C,
  status: u16,
  body: &[u8],
) -> Result<T, DecodeError> {
  if !is_success_status(status) {
    return Err(decode_non_2xx_error(codec, status, body));
  }
  codec.decode_slice(body)
}

/// Decodes a raw UTF-8 text response (such as `GET /v1/openapi.json`), preserving structured
/// Variational `ErrorBody` decoding on non-2xx responses.
#[cfg(feature = "serde")]
#[cfg_attr(
  docsrs,
  doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
)]
pub fn decode_omni_raw_utf8<C: JsonCodec>(
  codec: &C,
  status: u16,
  body: &[u8],
) -> Result<Utf8Bytes, DecodeError> {
  if !is_success_status(status) {
    return Err(decode_non_2xx_error(codec, status, body));
  }
  let text = core::str::from_utf8(body).map_err(|_| {
    DecodeError::InvalidUtf8(Utf8Bytes::from_static("response body is not valid UTF-8"))
  })?;
  Ok(Utf8Bytes::copy_from_str(text))
}
