//! Pluggable JSON codec seam and Variational Omni REST response decoders built on `tidecurl_utils`.

#[cfg(feature = "serde")]
use serde::de::DeserializeOwned;
#[cfg(feature = "serde")]
use tidecurl_utils::http::{is_success_status, trim_ascii_whitespace};
#[cfg(feature = "serde")]
#[cfg_attr(
  docsrs,
  doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
)]
pub use tidecurl_utils::{DefaultJsonCodec, JsonCodec, SerdeJson};
#[cfg(feature = "serde")]
use varcurl_types::{Utf8Bytes, error::ErrorBody};

#[cfg(feature = "serde")]
use crate::error::{ApiErrorResponse, DecodeError, HttpStatusError};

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
  codec.decode_slice(body).map_err(DecodeError::from)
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
