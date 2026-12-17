//! Configurable and validated Variational Omni REST and legacy stats endpoint URLs built on
//! `tidecurl_utils::ValidatedEndpoint`.

use std::string::String;

pub use tidecurl_utils::ValidatedEndpoint;
use varcurl_types::Utf8Bytes;
use vitrina::View;

use crate::{
  error::{EndpointConfigError, EndpointUrlField},
  http::EndpointHost,
  network::{Environment, LEGACY_STATS_BASE_URL},
};

fn validate_http_base_url(
  field: EndpointUrlField,
  raw: &str,
) -> Result<ValidatedEndpoint, EndpointConfigError> {
  ValidatedEndpoint::parse_http_base(raw).map_err(|reason| EndpointConfigError::new(field, reason))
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
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Endpoints {
  environment: Environment,
  rest: ValidatedEndpoint,
  legacy_stats: ValidatedEndpoint,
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
      rest: ValidatedEndpoint::parse_http_base(environment.base_url())
        .expect("canonical Variational Omni REST URL is valid"),
      legacy_stats: ValidatedEndpoint::parse_http_base(LEGACY_STATS_BASE_URL)
        .expect("canonical Variational legacy stats URL is valid"),
    }
  }

  /// Validates and constructs [`Endpoints`] from [`EndpointOptions`].
  pub fn from_options(options: &EndpointOptions) -> Result<Self, EndpointConfigError> {
    let env = options.environment();
    let rest = match options.rest_base_url() {
      Some(url) => validate_http_base_url(EndpointUrlField::RestBase, url)?,
      None => validate_http_base_url(EndpointUrlField::RestBase, env.base_url())?,
    };
    let legacy_stats = match options.legacy_stats_base_url() {
      Some(url) => validate_http_base_url(EndpointUrlField::LegacyStatsBase, url)?,
      None => validate_http_base_url(EndpointUrlField::LegacyStatsBase, LEGACY_STATS_BASE_URL)?,
    };
    Ok(Self {
      environment: env,
      rest,
      legacy_stats,
    })
  }

  /// Returns the target Variational Omni deployment [`Environment`].
  #[inline]
  pub const fn environment(&self) -> Environment {
    self.environment
  }

  /// Returns the validated REST `/v1` [`ValidatedEndpoint`].
  #[inline]
  pub const fn rest_endpoint(&self) -> &ValidatedEndpoint {
    &self.rest
  }

  /// Returns the validated legacy stats [`ValidatedEndpoint`].
  #[inline]
  pub const fn legacy_stats_endpoint(&self) -> &ValidatedEndpoint {
    &self.legacy_stats
  }

  /// Returns the validated [`ValidatedEndpoint`] for `host`.
  #[inline]
  pub const fn endpoint_for(&self, host: EndpointHost) -> &ValidatedEndpoint {
    match host {
      EndpointHost::OmniApi => &self.rest,
      EndpointHost::LegacyStats => &self.legacy_stats,
    }
  }

  /// Returns the normalized REST `/v1` base URL without trailing slash.
  #[inline]
  pub fn rest_base_url(&self) -> &str {
    self.rest.as_str()
  }

  /// Returns the normalized legacy stats base URL without trailing slash.
  #[inline]
  pub fn legacy_stats_base_url(&self) -> &str {
    self.legacy_stats.as_str()
  }

  /// Returns the normalized base URL for `host`.
  #[inline]
  pub fn base_url_for(&self, host: EndpointHost) -> &str {
    self.endpoint_for(host).as_str()
  }

  /// Joins the normalized base URL for `host` with a request `path_and_query`.
  #[inline]
  pub fn resolve_url(&self, host: EndpointHost, path_and_query: &str) -> Utf8Bytes {
    self.endpoint_for(host).join_path_and_query(path_and_query)
  }
}

impl Default for Endpoints {
  #[inline]
  fn default() -> Self {
    Self::mainnet()
  }
}
