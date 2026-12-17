//! Instrument specification and ticker read operations (`/v1/instruments*`, `/v1/tickers*`).

use varcurl_types::{
  Page, Symbol,
  market::{Instrument, Ticker},
};
use vitrina::View;

#[cfg(feature = "serde")]
use crate::{
  error::{DecodeError, EncodeError},
  http::{
    body::{EncodedBody, encode_path_with_segment},
    codec::{JsonCodec, decode_omni_response},
    operation::EncodedRequest,
  },
  network::HttpMethod,
};
use crate::{
  http::operation::{EndpointHost, HttpOperation},
  network::AuthScope,
};

#[cfg(feature = "serde")]
pub(crate) fn validate_non_empty_symbol(symbol: &Symbol) -> Result<&str, EncodeError> {
  let s = symbol.as_str();
  if s.trim().is_empty() {
    return Err(EncodeError::InvalidParameter(
      varcurl_types::Utf8Bytes::from_static("symbol must not be empty"),
    ));
  }
  Ok(s)
}

/// `GET /v1/instruments` — lists all tradeable Variational Omni instruments.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
pub struct ListInstruments;

impl HttpOperation for ListInstruments {
  type Response = Page<Instrument>;
  const HOST: EndpointHost = EndpointHost::OmniApi;
  const SCOPE: AuthScope = AuthScope::Read;
  const REPLAY_GUARDED: bool = false;
  const WEIGHT: u32 = 1;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    Ok(EncodedRequest::new(
      Self::HOST,
      HttpMethod::Get,
      "/v1/instruments",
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

/// `GET /v1/instruments/{symbol}` — fetches one instrument specification by symbol.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(attrs(inline)))]
pub struct GetInstrument {
  /// Target instrument symbol (for example, `BTC-PERP`).
  #[view(new(into))]
  symbol: Symbol,
}

impl HttpOperation for GetInstrument {
  type Response = Instrument;
  const HOST: EndpointHost = EndpointHost::OmniApi;
  const SCOPE: AuthScope = AuthScope::Read;
  const REPLAY_GUARDED: bool = false;
  const WEIGHT: u32 = 1;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let symbol = validate_non_empty_symbol(&self.symbol)?;
    let path = encode_path_with_segment("/v1/instruments/", symbol);
    Ok(EncodedRequest::new(
      Self::HOST,
      HttpMethod::Get,
      path,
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

/// `GET /v1/tickers` — lists latest mark and index price tickers across all instruments.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
pub struct ListTickers;

impl HttpOperation for ListTickers {
  type Response = Page<Ticker>;
  const HOST: EndpointHost = EndpointHost::OmniApi;
  const SCOPE: AuthScope = AuthScope::Read;
  const REPLAY_GUARDED: bool = false;
  const WEIGHT: u32 = 1;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    Ok(EncodedRequest::new(
      Self::HOST,
      HttpMethod::Get,
      "/v1/tickers",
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

/// `GET /v1/tickers/{symbol}` — fetches latest mark and index price ticker for one instrument.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(attrs(inline)))]
pub struct GetTicker {
  /// Target instrument symbol (for example, `BTC-PERP`).
  #[view(new(into))]
  symbol: Symbol,
}

impl HttpOperation for GetTicker {
  type Response = Ticker;
  const HOST: EndpointHost = EndpointHost::OmniApi;
  const SCOPE: AuthScope = AuthScope::Read;
  const REPLAY_GUARDED: bool = false;
  const WEIGHT: u32 = 1;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let symbol = validate_non_empty_symbol(&self.symbol)?;
    let path = encode_path_with_segment("/v1/tickers/", symbol);
    Ok(EncodedRequest::new(
      Self::HOST,
      HttpMethod::Get,
      path,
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
