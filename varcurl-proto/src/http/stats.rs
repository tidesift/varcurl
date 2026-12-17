//! Legacy unauthenticated public market statistics operation (`GET /metadata/v2/stats`).

use varcurl_types::stats::MarketStats;

#[cfg(feature = "serde")]
use crate::{
  error::{DecodeError, EncodeError},
  http::{
    body::EncodedBody,
    codec::{JsonCodec, decode_omni_response},
    operation::EncodedRequest,
  },
  network::HttpMethod,
};
use crate::{
  http::operation::{EndpointHost, HttpOperation},
  network::AuthScope,
};

/// `GET /metadata/v2/stats` — fetches platform-wide and per-listing public market statistics from
/// Variational's legacy unauthenticated stats host.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
pub struct GetMarketStats;

impl HttpOperation for GetMarketStats {
  type Response = MarketStats;
  const HOST: EndpointHost = EndpointHost::LegacyStats;
  const SCOPE: AuthScope = AuthScope::Public;
  const REPLAY_GUARDED: bool = false;
  const WEIGHT: u32 = 1;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    Ok(EncodedRequest::new(
      Self::HOST,
      HttpMethod::Get,
      "/metadata/v2/stats",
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
