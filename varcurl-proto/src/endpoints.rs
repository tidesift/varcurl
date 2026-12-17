//! Configurable and validated Variational Omni REST and legacy stats endpoint URLs.

use std::string::String;

use varcurl_types::Utf8Bytes;
use vitrina::View;

use crate::{
  error::{EndpointConfigError, EndpointUrlField, InvalidEndpointUrlReason},
  http::EndpointHost,
  network::{Environment, LEGACY_STATS_BASE_URL},
  utf8_from_string,
};

fn validate_http_base_url(
  field: EndpointUrlField,
  raw: &str,
) -> Result<Utf8Bytes, EndpointConfigError> {
  let trimmed = raw.trim();
  if trimmed.is_empty() {
    return Err(EndpointConfigError::new(
      field,
      InvalidEndpointUrlReason::Empty,
    ));
  }
  if trimmed
    .bytes()
    .any(|b| b.is_ascii_whitespace() || b.is_ascii_control())
  {
    return Err(EndpointConfigError::new(
      field,
      InvalidEndpointUrlReason::InvalidCharacters,
    ));
  }
  if trimmed.contains('?') || trimmed.contains('#') {
    return Err(EndpointConfigError::new(
      field,
      InvalidEndpointUrlReason::ContainsQueryOrFragment,
    ));
  }
  let rest = trimmed
    .strip_prefix("https://")
    .or_else(|| trimmed.strip_prefix("http://"))
    .ok_or_else(|| EndpointConfigError::new(field, InvalidEndpointUrlReason::InvalidScheme))?;
  let host = rest.split('/').next().unwrap_or("");
  if host.is_empty() || host.starts_with(':') {
    return Err(EndpointConfigError::new(
      field,
      InvalidEndpointUrlReason::MissingHost,
    ));
  }
  let normalized = trimmed.trim_end_matches('/');
  Ok(Utf8Bytes::copy_from_str(normalized))
}

/// Optional URL overrides used to construct [`Endpoints`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(get(attrs(inline)))]
pub struct EndpointOptions {
  /// Target Variational Omni environment supplying default URLs.
  #[view(get(const), with(attrs(inline)))]
  environment: Environment,
  /// Optional override for the `/v1` REST base URL.
  #[view(option, skip(ref, ref_mut), with(into, attrs(inline)))]
  rest_base_url: Option<String>,
  /// Optional override for the unauthenticated legacy stats base URL (`/metadata/v2/stats`).
  #[view(option, skip(ref, ref_mut), with(into, attrs(inline)))]
  legacy_stats_base_url: Option<String>,
}

impl EndpointOptions {
  /// Creates options targeting the canonical Variational Omni URLs for `environment`.
  #[inline]
  pub const fn official(environment: Environment) -> Self {
    Self {
      environment,
      rest_base_url: None,
      legacy_stats_base_url: None,
    }
  }

  /// Validates all overrides and constructs resolved [`Endpoints`].
  #[inline]
  pub fn resolve(&self) -> Result<Endpoints, EndpointConfigError> {
    Endpoints::from_options(self)
  }
}

/// Validated base URLs for Variational Omni REST `/v1` and legacy public stats hosts.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(attrs(inline)))]
pub struct Endpoints {
  /// Target Variational Omni deployment environment.
  #[view(get(const))]
  environment: Environment,
  /// Normalized REST `/v1` base URL without trailing slash.
  rest_base_url: Utf8Bytes,
  /// Normalized legacy stats base URL without trailing slash.
  legacy_stats_base_url: Utf8Bytes,
}

impl Endpoints {
  /// Returns canonical mainnet endpoints (`https://api.omni.variational.io`).
  #[inline]
  pub fn mainnet() -> Self {
    Self::for_environment(Environment::Mainnet)
  }

  /// Returns canonical testnet endpoints (`https://api.omni.testnet.variational.io`).
  #[inline]
  pub fn testnet() -> Self {
    Self::for_environment(Environment::Testnet)
  }

  /// Returns canonical endpoints for `environment`.
  #[inline]
  pub fn for_environment(environment: Environment) -> Self {
    Self {
      environment,
      rest_base_url: Utf8Bytes::from_static(environment.base_url()),
      legacy_stats_base_url: Utf8Bytes::from_static(LEGACY_STATS_BASE_URL),
    }
  }

  /// Validates and constructs [`Endpoints`] from [`EndpointOptions`].
  pub fn from_options(options: &EndpointOptions) -> Result<Self, EndpointConfigError> {
    let env = options.environment();
    let rest_base_url = match options.rest_base_url() {
      Some(url) => validate_http_base_url(EndpointUrlField::RestBase, url)?,
      None => Utf8Bytes::from_static(env.base_url()),
    };
    let legacy_stats_base_url = match options.legacy_stats_base_url() {
      Some(url) => validate_http_base_url(EndpointUrlField::LegacyStatsBase, url)?,
      None => Utf8Bytes::from_static(LEGACY_STATS_BASE_URL),
    };
    Ok(Self {
      environment: env,
      rest_base_url,
      legacy_stats_base_url,
    })
  }

  /// Returns the normalized base URL for `host`.
  #[inline]
  pub fn base_url_for(&self, host: EndpointHost) -> &str {
    match host {
      EndpointHost::OmniApi => self.rest_base_url.as_str(),
      EndpointHost::LegacyStats => self.legacy_stats_base_url.as_str(),
    }
  }

  /// Joins the normalized base URL for `host` with a request `path_and_query`.
  pub fn resolve_url(&self, host: EndpointHost, path_and_query: &str) -> Utf8Bytes {
    let base = self.base_url_for(host);
    let mut out = String::with_capacity(base.len() + path_and_query.len() + 1);
    out.push_str(base);
    if !path_and_query.starts_with('/') && !path_and_query.is_empty() {
      out.push('/');
    }
    out.push_str(path_and_query);
    utf8_from_string(out)
  }
}

impl Default for Endpoints {
  #[inline]
  fn default() -> Self {
    Self::mainnet()
  }
}
