use core::{fmt, str::FromStr};

use derive_more::{From, Into};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use vitrina::View;

use crate::{
  Decimal,
  error::{
    ParseChildOrderSizeError, ParseMarginModeError, ParseSideError, ParseTriggerByError,
    ParseUuidError,
  },
};

#[cfg(any(feature = "std", feature = "alloc"))]
use crate::{Utf8Bytes, error::ParseClientOrderIdError};

macro_rules! uuid_id {
  ($name:ident, $description:literal) => {
    #[doc = $description]
    #[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, From, Into, View)]
    #[view(view = copy, get(const, attrs(inline)))]
    #[view(new(
      const,
      attrs(inline),
      doc = "Creates an identifier from a raw [`Uuid`]."
    ))]
    #[repr(transparent)]
    #[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
    #[cfg_attr(feature = "serde", serde(transparent))]
    pub struct $name(#[view(get(rename = as_uuid, doc = "Returns the underlying [`Uuid`]."))] Uuid);

    impl AsRef<Uuid> for $name {
      #[inline]
      fn as_ref(&self) -> &Uuid {
        &self.0
      }
    }

    impl fmt::Display for $name {
      #[inline]
      fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
      }
    }

    impl FromStr for $name {
      type Err = ParseUuidError;

      #[inline]
      fn from_str(s: &str) -> Result<Self, Self::Err> {
        Uuid::parse_str(s).map(Self).map_err(ParseUuidError)
      }
    }

    impl TryFrom<&str> for $name {
      type Error = ParseUuidError;

      #[inline]
      fn try_from(s: &str) -> Result<Self, Self::Error> {
        s.parse()
      }
    }
  };
}

uuid_id!(OrderId, "Server-assigned UUID identifying an order.");
uuid_id!(
  TradeId,
  "Server-assigned UUID identifying a confirmed fill."
);

/// Side of an order or confirmed trade (`"buy"` or `"sell"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline), doc = "Returns the wire-format side string."),
  display,
  rename_all = "snake_case",
  is(attrs(inline)),
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum Side {
  /// Buy (`"buy"`).
  Buy,
  /// Sell (`"sell"`).
  Sell,
}

impl Side {
  /// Returns the opposite side.
  #[inline]
  pub const fn opposite(self) -> Self {
    match self {
      Self::Buy => Self::Sell,
      Self::Sell => Self::Buy,
    }
  }

  fn from_str_inner(s: &str) -> Result<Self, ParseSideError> {
    match s {
      "buy" => Ok(Self::Buy),
      "sell" => Ok(Self::Sell),
      _ => Err(ParseSideError(())),
    }
  }
}

closed_str_enum_impls!(Side, ParseSideError);

/// Price reference that decides when a waiting limit, take-profit, or stop-loss order triggers.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(
    attrs(inline),
    doc = "Returns the wire-format trigger price source string.",
  ),
  display,
  rename_all = "snake_case",
  is(attrs(inline)),
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum TriggerBy {
  /// The market's mark price (`"mark"`).
  Mark,
  /// The executable OLP quote price at which the order would fill (`"quote"`).
  Quote,
}

impl TriggerBy {
  fn from_str_inner(s: &str) -> Result<Self, ParseTriggerByError> {
    match s {
      "mark" => Ok(Self::Mark),
      "quote" => Ok(Self::Quote),
      _ => Err(ParseTriggerByError(())),
    }
  }
}

closed_str_enum_impls!(TriggerBy, ParseTriggerByError);

/// Margin mode for an instrument or position (`"cross"` or `"isolated"`).
///
/// Unifies the OpenAPI `MarginMode` and `PositionMarginMode` schemas, which share the same
/// two-variant representation.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline), doc = "Returns the wire-format margin mode string."),
  display,
  rename_all = "snake_case",
  is(attrs(inline)),
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum MarginMode {
  /// Shared cross-margin collateral (`"cross"`).
  Cross,
  /// Collateral isolated to a single market (`"isolated"`).
  Isolated,
}

impl MarginMode {
  fn from_str_inner(s: &str) -> Result<Self, ParseMarginModeError> {
    match s {
      "cross" => Ok(Self::Cross),
      "isolated" => Ok(Self::Isolated),
      _ => Err(ParseMarginModeError(())),
    }
  }
}

closed_str_enum_impls!(MarginMode, ParseMarginModeError);

/// Size behavior for a take-profit or stop-loss child order attached to a parent order.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(
  view = copy,
  as_str(
    attrs(inline),
    doc = "Returns the wire-format child order sizing mode string.",
  ),
  display,
  rename_all = "snake_case",
  is(attrs(inline)),
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum ChildOrderSize {
  /// Use the parent order's size (`"parent"`, API default).
  #[default]
  Parent,
  /// Use the full open position size when triggered (`"position"`).
  Position,
}

impl ChildOrderSize {
  fn from_str_inner(s: &str) -> Result<Self, ParseChildOrderSizeError> {
    match s {
      "parent" => Ok(Self::Parent),
      "position" => Ok(Self::Position),
      _ => Err(ParseChildOrderSizeError(())),
    }
  }
}

closed_str_enum_impls!(ChildOrderSize, ParseChildOrderSizeError);

/// Precision limits for submitted order prices on an instrument.
///
/// Orders whose `price` or `trigger_price` violate these rules are rejected with
/// `invalid_price_increment`. Trailing fractional zeros do not affect validation.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  new(
    const,
    attrs(inline),
    doc = "Creates a `PricePrecision` rule from its three precision bounds.",
  ),
  get(const, attrs(inline)),
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PricePrecision {
  /// Decimal places always allowed for prices of `1` or more, regardless of the integer part.
  min_decimal_figures: i32,
  /// Maximum significant digits for prices strictly below `1` (leading zeros excluded).
  max_decimal_only_figures: i32,
  /// Maximum significant digits for prices of `1` or more that use more than
  /// [`min_decimal_figures`](Self::min_decimal_figures) decimal places.
  max_significant_figures: i32,
}

impl PricePrecision {
  /// Returns `true` if `price` is strictly positive and satisfies these precision bounds.
  ///
  /// Trailing fractional zeros are normalized away before checking, matching the venue rule.
  pub fn is_valid_price(&self, price: Decimal) -> bool {
    let norm = price.normalize();
    if !norm.is_positive() {
      return false;
    }

    let Ok(min_dec) = u32::try_from(self.min_decimal_figures) else {
      return false;
    };
    let Ok(max_dec_only) = u32::try_from(self.max_decimal_only_figures) else {
      return false;
    };
    let Ok(max_sig) = u32::try_from(self.max_significant_figures) else {
      return false;
    };

    let raw = norm.inner();
    let mut mantissa = raw.mantissa().unsigned_abs();
    let mut sig_digits: u32 = 0;
    while mantissa > 0 {
      sig_digits += 1;
      mantissa /= 10;
    }

    if norm >= Decimal::ONE {
      raw.scale() <= min_dec || sig_digits <= max_sig
    } else {
      sig_digits <= max_dec_only
    }
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
string_value!(
  Symbol,
  "Public Variational Omni instrument symbol (for example, `BTC-PERP` or `XAU-SWAP`)."
);

#[cfg(any(feature = "std", feature = "alloc"))]
string_value!(
  Cursor,
  "Opaque pagination cursor returned in `next` or `prev` by paginated `/v1` list endpoints."
);

#[cfg(any(feature = "std", feature = "alloc"))]
string_value!(
  RequestId,
  "Server-generated request correlation identifier from `x-request-id` or `ErrorBody.request_id`."
);

/// Validated client-supplied order identifier (`1..=36` ASCII characters in `[A-Za-z0-9_:-]`).
///
/// Client order identifiers are unique per account across all historical orders and should be
/// reused when retrying ambiguous `outcome_unknown` placements to prevent duplicate orders.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, derive_more::Into, View)]
#[repr(transparent)]
pub struct ClientOrderId(
  #[view(get(
    rename = as_str,
    attrs(inline),
    doc = "Returns the underlying string slice.",
  ))]
  Utf8Bytes,
);

#[cfg(any(feature = "std", feature = "alloc"))]
impl ClientOrderId {
  /// Maximum allowed byte length of a client order identifier (`36`).
  pub const MAX_LEN: usize = 36;

  /// Validates and constructs a [`ClientOrderId`].
  ///
  /// # Errors
  ///
  /// Returns [`ParseClientOrderIdError`] if `value` is empty, longer than 36 bytes, or contains
  /// any byte outside `[A-Za-z0-9_:-]`.
  pub fn new(value: impl AsRef<str>) -> Result<Self, ParseClientOrderIdError> {
    let s = value.as_ref();
    Self::validate(s)?;
    Ok(Self(Utf8Bytes::copy_from_str(s)))
  }

  fn validate(s: &str) -> Result<(), ParseClientOrderIdError> {
    if s.is_empty() {
      return Err(ParseClientOrderIdError::Empty);
    }
    if s.len() > Self::MAX_LEN {
      return Err(ParseClientOrderIdError::TooLong(s.len()));
    }
    for &b in s.as_bytes() {
      if !(b.is_ascii_alphanumeric() || matches!(b, b'_' | b':' | b'-')) {
        return Err(ParseClientOrderIdError::InvalidByte(b));
      }
    }
    Ok(())
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
impl fmt::Display for ClientOrderId {
  #[inline]
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_str(self.0.as_str())
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
impl AsRef<str> for ClientOrderId {
  #[inline]
  fn as_ref(&self) -> &str {
    self.0.as_str()
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
impl core::borrow::Borrow<str> for ClientOrderId {
  #[inline]
  fn borrow(&self) -> &str {
    self.0.as_str()
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
impl FromStr for ClientOrderId {
  type Err = ParseClientOrderIdError;

  #[inline]
  fn from_str(s: &str) -> Result<Self, Self::Err> {
    Self::new(s)
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
impl TryFrom<&str> for ClientOrderId {
  type Error = ParseClientOrderIdError;

  #[inline]
  fn try_from(s: &str) -> Result<Self, Self::Error> {
    Self::new(s)
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
impl TryFrom<Utf8Bytes> for ClientOrderId {
  type Error = ParseClientOrderIdError;

  #[inline]
  fn try_from(s: Utf8Bytes) -> Result<Self, ParseClientOrderIdError> {
    Self::validate(s.as_str())?;
    Ok(Self(s))
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
impl TryFrom<std::string::String> for ClientOrderId {
  type Error = ParseClientOrderIdError;

  #[inline]
  fn try_from(s: std::string::String) -> Result<Self, ParseClientOrderIdError> {
    Self::validate(s.as_str())?;
    Ok(Self(crate::utf8_from_string(s)))
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
impl PartialEq<str> for ClientOrderId {
  #[inline]
  fn eq(&self, other: &str) -> bool {
    self.0.as_str() == other
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
impl PartialEq<&str> for ClientOrderId {
  #[inline]
  fn eq(&self, other: &&str) -> bool {
    self.0.as_str() == *other
  }
}

#[cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
const _: () = {
  use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{Error, Visitor},
  };

  impl Serialize for ClientOrderId {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      serializer.serialize_str(self.as_str())
    }
  }

  impl<'de> Deserialize<'de> for ClientOrderId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      struct ClientOrderIdVisitor;

      impl Visitor<'_> for ClientOrderIdVisitor {
        type Value = ClientOrderId;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
          formatter.write_str("a client order id (1-36 ASCII [A-Za-z0-9_:-] characters)")
        }

        fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
        where
          E: Error,
        {
          ClientOrderId::new(value).map_err(Error::custom)
        }

        fn visit_string<E>(self, value: std::string::String) -> Result<Self::Value, E>
        where
          E: Error,
        {
          ClientOrderId::try_from(value).map_err(Error::custom)
        }
      }

      deserializer.deserialize_string(ClientOrderIdVisitor)
    }
  }
};

/// Paginated or unpaginated list envelope returned by `/v1` collection endpoints.
///
/// Unifies the OpenAPI `Page_Instrument`, `Page_Ticker`, `Page_Position`, `Page_Order`, and
/// `Page_Fill` schemas. Only `/v1/orders/history` and `/v1/fills` populate `next` and `prev`
/// cursors; other list endpoints return all items with both cursors omitted.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Page<T> {
  /// The slice of items in this page.
  #[view(into(attrs(inline)))]
  results: std::vec::Vec<T>,
  /// The cursor for older results (`next`), if any.
  #[view(get(rename = next_cursor))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next: Option<Cursor>,
  /// The cursor for newer results (`prev`), if any.
  #[view(get(rename = prev_cursor))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  prev: Option<Cursor>,
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl<T> Page<T> {
  /// Returns the number of items in this page.
  #[inline]
  pub const fn len(&self) -> usize {
    self.results.len()
  }

  /// Returns `true` if this page contains no items.
  #[inline]
  pub const fn is_empty(&self) -> bool {
    self.results.is_empty()
  }
}
