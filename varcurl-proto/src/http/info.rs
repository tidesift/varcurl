//! API information and operational status operations (`GET /v1/openapi.json`, `GET /v1/status`).

use varcurl_types::{Utf8Bytes, market::Status};

#[cfg(feature = "serde")]
use crate::{
  error::{DecodeError, EncodeError},
  http::{
    body::EncodedBody,
    codec::{JsonCodec, decode_omni_raw_utf8, decode_omni_response},
    operation::EncodedRequest,
  },
  network::HttpMethod,
};
use crate::{
  http::operation::{EndpointHost, HttpOperation},
  network::AuthScope,
};

/// `GET /v1/openapi.json` — fetches Variational Omni's live OpenAPI 3.1.0 specification JSON.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
pub struct GetOpenApiSpec;

impl HttpOperation for GetOpenApiSpec {
  type Response = Utf8Bytes;
  const HOST: EndpointHost = EndpointHost::OmniApi;
  const SCOPE: AuthScope = AuthScope::Read;
  const REPLAY_GUARDED: bool = false;
  const WEIGHT: u32 = 1;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    Ok(EncodedRequest::new(
      Self::HOST,
      HttpMethod::Get,
      "/v1/openapi.json",
      EncodedBody::Empty,
      Self::SCOPE,
      Self::REPLAY_GUARDED,
      Self::WEIGHT,
    ))
  }

  #[cfg(feature = "serde")]
  fn decode<C: JsonCodec>(
    &self,
    codec: &C,
    status: u16,
    body: &[u8],
  ) -> Result<Self::Response, DecodeError> {
    decode_omni_raw_utf8(codec, status, body)
  }
}

/// `GET /v1/status` — fetches Variational Omni's current operational status (`ok`, `cancel_only`,
/// or `maintenance`).
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
pub struct GetStatus;

impl HttpOperation for GetStatus {
  type Response = Status;
  const HOST: EndpointHost = EndpointHost::OmniApi;
  const SCOPE: AuthScope = AuthScope::Read;
  const REPLAY_GUARDED: bool = false;
  const WEIGHT: u32 = 1;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    Ok(EncodedRequest::new(
      Self::HOST,
      HttpMethod::Get,
      "/v1/status",
      EncodedBody::Empty,
      Self::SCOPE,
      Self::REPLAY_GUARDED,
      Self::WEIGHT,
    ))
  }

  #[cfg(feature = "serde")]
  fn decode<C: JsonCodec>(
    &self,
    codec: &C,
    status: u16,
    body: &[u8],
  ) -> Result<Self::Response, DecodeError> {
    decode_omni_response(codec, status, body)
  }
}
