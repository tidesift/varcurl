//! Confirmed fill history operation (`GET /v1/fills`).

use varcurl_types::{Page, fill::Fill, order::HistoryQuery};
use vitrina::View;

#[cfg(feature = "serde")]
use crate::{
  error::{DecodeError, EncodeError},
  http::{
    body::EncodedBody,
    codec::{JsonCodec, decode_omni_response},
    operation::EncodedRequest,
    order::encode_history_query,
  },
  network::HttpMethod,
};
use crate::{
  http::operation::{EndpointHost, HttpOperation},
  network::AuthScope,
};

/// `GET /v1/fills` — paginated confirmed trade, settlement, and liquidation fills ordered
/// newest-first.
///
/// For incremental fill polling, Variational recommends setting `start` 10 seconds before the
/// newest observed fill timestamp (`ClockOffsetTracker::recommended_fill_poll_start_ms`) and
/// deduplicating by `Fill::trade_id`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(attrs(inline)))]
pub struct ListFills {
  /// Optional filter, time window (`start`/`end` ms), page size (`1..=500`), and pagination cursor.
  query: HistoryQuery,
}

impl HttpOperation for ListFills {
  type Response = Page<Fill>;
  const HOST: EndpointHost = EndpointHost::OmniApi;
  const SCOPE: AuthScope = AuthScope::Read;
  const REPLAY_GUARDED: bool = false;
  const WEIGHT: u32 = 1;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let path_and_query = encode_history_query("/v1/fills", &self.query)?;
    Ok(EncodedRequest::new(
      Self::HOST,
      HttpMethod::Get,
      path_and_query,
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
