//! Account equity, margin summary, and position read operations (`/v1/account`, `/v1/positions*`).

use varcurl_types::{
  Page, Symbol,
  account::{Account, Position},
};
use vitrina::View;

#[cfg(feature = "serde")]
use crate::{
  error::{DecodeError, EncodeError},
  http::{
    body::{EncodedBody, encode_path_with_segment},
    codec::{JsonCodec, decode_omni_response},
    market::validate_non_empty_symbol,
    operation::EncodedRequest,
  },
  network::HttpMethod,
};
use crate::{
  http::operation::{EndpointHost, HttpOperation},
  network::AuthScope,
};

/// `GET /v1/account` — fetches the authenticated trading account's equity and cross/isolated
/// margin summary.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
pub struct GetAccount;

impl HttpOperation for GetAccount {
  type Response = Account;
  const HOST: EndpointHost = EndpointHost::OmniApi;
  const SCOPE: AuthScope = AuthScope::Read;
  const REPLAY_GUARDED: bool = false;
  const WEIGHT: u32 = 1;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    Ok(EncodedRequest::new(
      Self::HOST,
      HttpMethod::Get,
      "/v1/account",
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

/// `GET /v1/positions` — lists all open positions on the authenticated account.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
pub struct ListPositions;

impl HttpOperation for ListPositions {
  type Response = Page<Position>;
  const HOST: EndpointHost = EndpointHost::OmniApi;
  const SCOPE: AuthScope = AuthScope::Read;
  const REPLAY_GUARDED: bool = false;
  const WEIGHT: u32 = 1;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    Ok(EncodedRequest::new(
      Self::HOST,
      HttpMethod::Get,
      "/v1/positions",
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

/// `GET /v1/positions/{symbol}` — fetches the account's position for a single instrument symbol.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(attrs(inline)))]
pub struct GetPosition {
  /// Target instrument symbol (for example, `BTC-PERP`).
  #[view(new(into))]
  symbol: Symbol,
}

impl HttpOperation for GetPosition {
  type Response = Position;
  const HOST: EndpointHost = EndpointHost::OmniApi;
  const SCOPE: AuthScope = AuthScope::Read;
  const REPLAY_GUARDED: bool = false;
  const WEIGHT: u32 = 1;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let symbol = validate_non_empty_symbol(&self.symbol)?;
    let path = encode_path_with_segment("/v1/positions/", symbol);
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
