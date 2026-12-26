//! Offline regression guard verifying every concrete `HttpOperation` in `varcurl-proto` is
//! classified into exactly one of three disjoint buckets — public live reads
//! (`LIVE_PUBLIC_READ_OPS`), account-required private reads (`ACCOUNT_REQUIRED_OPS`), or
//! explicitly excluded mutating operations (`EXCLUDED_OPS`, each with a non-empty reason) — and
//! that `tests/live_wire.rs` exercises every listed public read across both sync and async HTTP
//! clients while never calling account-required or excluded operations.

#![cfg(all(feature = "std", not(miri)))]

use std::{
  collections::{BTreeMap, BTreeSet},
  fs,
  path::{Path, PathBuf},
};

/// Unauthenticated public Variational REST read operations exercised live under `strict-serde`
/// in `varcurl/tests/live_wire.rs`.
const LIVE_PUBLIC_READ_OPS: &[&str] = &["GetMarketStats"];

/// Authenticated `/v1/*` read operations (`AuthScope::Read`) requiring Ed25519 API key headers
/// (`x-variational-key`, `x-request-timestamp-ms`, `x-variational-signature`). Verified live to
/// return HTTP `401` (`missing_credentials`) on both Mainnet and Testnet without credentials.
/// Never called in zero-secret Tier 0 suites.
const ACCOUNT_REQUIRED_OPS: &[&str] = &[
  "GetAccount",
  "GetInstrument",
  "GetOpenApiSpec",
  "GetOrder",
  "GetPosition",
  "GetStatus",
  "GetTicker",
  "ListFills",
  "ListInstruments",
  "ListOrderHistory",
  "ListOrders",
  "ListPositions",
  "ListTickers",
];

/// Mutating `/v1/orders*` operations (`AuthScope::Trade`, replay-guarded) intentionally excluded
/// from live read suites, with explicit reasons.
const EXCLUDED_OPS: &[(&str, &str)] = &[
  (
    "CancelOrder",
    "mutating DELETE (trade scope): cancels an open order by order_id or client_order_id",
  ),
  (
    "CancelOrders",
    "mutating DELETE (trade scope): batch-cancels all cancelable orders globally or for a symbol",
  ),
  (
    "PlaceOrder",
    "mutating POST (trade scope): submits a live market, limit, take-profit, or stop-loss order",
  ),
];

#[derive(Debug, PartialEq, Eq)]
enum Tok {
  Ident(String),
  Punct(char),
}

fn is_ident_start(b: u8) -> bool {
  b.is_ascii_alphabetic() || b == b'_'
}

fn is_ident_continue(b: u8) -> bool {
  b.is_ascii_alphanumeric() || b == b'_'
}

/// Tokenizes Rust source into identifiers and single-character punctuation while stripping line
/// comments, nested block comments, normal/byte/raw string literals, and char literals.
fn tokenize(src: &str) -> Vec<Tok> {
  let bytes = src.as_bytes();
  let mut out = Vec::new();
  let mut i = 0usize;

  while i < bytes.len() {
    let b = bytes[i];

    if b.is_ascii_whitespace() {
      i += 1;
      continue;
    }

    if b == b'/' && bytes.get(i + 1) == Some(&b'/') {
      i += 2;
      while i < bytes.len() && bytes[i] != b'\n' {
        i += 1;
      }
      continue;
    }

    if b == b'/' && bytes.get(i + 1) == Some(&b'*') {
      i += 2;
      let mut depth = 1usize;
      while i < bytes.len() && depth > 0 {
        if bytes[i] == b'/' && bytes.get(i + 1) == Some(&b'*') {
          depth += 1;
          i += 2;
        } else if bytes[i] == b'*' && bytes.get(i + 1) == Some(&b'/') {
          depth -= 1;
          i += 2;
        } else {
          i += 1;
        }
      }
      continue;
    }

    if let Some(after_raw) = try_skip_raw_string(bytes, i) {
      i = after_raw;
      continue;
    }

    if matches!(b, b'b' | b'c') && bytes.get(i + 1) == Some(&b'"') {
      i = skip_quoted_string(bytes, i + 1);
      continue;
    }

    if b == b'"' {
      i = skip_quoted_string(bytes, i);
      continue;
    }

    if b == b'b' && bytes.get(i + 1) == Some(&b'\'') {
      i = skip_char_literal(src, i + 1);
      continue;
    }

    if b == b'\'' {
      if let Some(after_char) = try_skip_char_literal(src, i) {
        i = after_char;
      } else {
        out.push(Tok::Punct('\''));
        i += 1;
      }
      continue;
    }

    if is_ident_start(b) {
      let start = i;
      i += 1;
      while i < bytes.len() && is_ident_continue(bytes[i]) {
        i += 1;
      }
      out.push(Tok::Ident(src[start..i].to_owned()));
      continue;
    }

    if !b.is_ascii() {
      if let Some(ch) = src[i..].chars().next() {
        i += ch.len_utf8();
      } else {
        i += 1;
      }
      continue;
    }

    out.push(Tok::Punct(char::from(b)));
    i += 1;
  }

  out
}

fn try_skip_raw_string(bytes: &[u8], start: usize) -> Option<usize> {
  let r_pos = match bytes[start] {
    b'r' => start,
    b'b' | b'c' if bytes.get(start + 1) == Some(&b'r') => start + 1,
    _ => return None,
  };
  let mut j = r_pos + 1;
  while bytes.get(j) == Some(&b'#') {
    j += 1;
  }
  if bytes.get(j) != Some(&b'"') {
    return None;
  }
  let hashes = j - (r_pos + 1);
  j += 1;
  while j < bytes.len() {
    if bytes[j] == b'"' {
      let mut matched = 0usize;
      while matched < hashes && bytes.get(j + 1 + matched) == Some(&b'#') {
        matched += 1;
      }
      if matched == hashes {
        return Some(j + 1 + hashes);
      }
    }
    j += 1;
  }
  Some(bytes.len())
}

fn skip_quoted_string(bytes: &[u8], quote_pos: usize) -> usize {
  let mut i = quote_pos + 1;
  while i < bytes.len() {
    if bytes[i] == b'\\' {
      i = (i + 2).min(bytes.len());
    } else if bytes[i] == b'"' {
      return i + 1;
    } else {
      i += 1;
    }
  }
  bytes.len()
}

fn try_skip_char_literal(src: &str, quote_pos: usize) -> Option<usize> {
  let bytes = src.as_bytes();
  let next = *bytes.get(quote_pos + 1)?;
  if next == b'\\' {
    return Some(skip_char_literal(src, quote_pos));
  }
  let ch = src[quote_pos + 1..].chars().next()?;
  let closing = quote_pos + 1 + ch.len_utf8();
  if bytes.get(closing) == Some(&b'\'') {
    Some(closing + 1)
  } else {
    None
  }
}

fn skip_char_literal(src: &str, quote_pos: usize) -> usize {
  let bytes = src.as_bytes();
  let mut i = quote_pos + 1;
  while i < bytes.len() {
    if bytes[i] == b'\\' {
      i = (i + 2).min(bytes.len());
    } else if bytes[i] == b'\'' {
      return i + 1;
    } else {
      i += 1;
    }
  }
  bytes.len()
}

/// Extracts all concrete `impl HttpOperation for <Name> {` type names from Rust source.
fn extract_concrete_http_operations(src: &str) -> Vec<String> {
  let tokens = tokenize(src);
  let mut ops = Vec::new();
  let mut i = 0usize;
  while i + 4 < tokens.len() {
    if matches!(&tokens[i], Tok::Ident(id) if id == "impl")
      && matches!(&tokens[i + 1], Tok::Ident(id) if id == "HttpOperation")
      && matches!(&tokens[i + 2], Tok::Ident(id) if id == "for")
      && let Tok::Ident(op_name) = &tokens[i + 3]
      && tokens[i + 4] == Tok::Punct('{')
    {
      ops.push(op_name.clone());
      i += 5;
      continue;
    }
    i += 1;
  }
  ops
}

/// Extracts `fn <name>(...) { ... }` identifier sets from Rust source, keyed by function name.
fn extract_fn_body_idents(src: &str) -> BTreeMap<String, BTreeSet<String>> {
  let tokens = tokenize(src);
  let mut result = BTreeMap::new();
  let mut i = 0usize;
  while i + 2 < tokens.len() {
    if matches!(&tokens[i], Tok::Ident(id) if id == "fn")
      && let Tok::Ident(fn_name) = &tokens[i + 1]
    {
      let mut j = i + 2;
      while j < tokens.len() && tokens[j] != Tok::Punct('{') && tokens[j] != Tok::Punct(';') {
        j += 1;
      }
      if tokens.get(j) == Some(&Tok::Punct('{')) {
        let mut depth = 1usize;
        let mut k = j + 1;
        let mut idents = BTreeSet::new();
        while k < tokens.len() && depth > 0 {
          match &tokens[k] {
            Tok::Punct('{') => depth += 1,
            Tok::Punct('}') => depth -= 1,
            Tok::Ident(id) => {
              idents.insert(id.clone());
            }
            Tok::Punct(_) => {}
          }
          k += 1;
        }
        result.insert(fn_name.clone(), idents);
        i = k;
        continue;
      }
    }
    i += 1;
  }
  result
}

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
  let entries =
    fs::read_dir(dir).unwrap_or_else(|err| panic!("failed to read {}: {err}", dir.display()));
  for entry in entries {
    let path = entry
      .unwrap_or_else(|err| panic!("failed to read entry in {}: {err}", dir.display()))
      .path();
    if path.is_dir() {
      collect_rs_files(&path, out);
    } else if path.extension().is_some_and(|ext| ext == "rs") {
      out.push(path);
    }
  }
}

#[test]
fn scanner_self_test_ignores_comments_strings_and_blanket_impls() {
  let sample = r###"
    // impl HttpOperation for FakeLineComment { }
    /* outer /* impl HttpOperation for FakeNestedBlock { } */ */
    const RAW: &str = r#"impl HttpOperation for FakeRawString { }"#;
    const STR: &str = "impl HttpOperation for FakeString { \"escaped\" }";
    impl<T: HttpOperation + ?Sized> HttpOperation for &T {}
    impl HttpOperation for RealOpA {}
    impl HttpOperation for RealOpB {}

    fn sample_tier<'a>(x: &'a str) {
      let _brace = '{';
      let _esc = '\'';
      let _s = "FakeInString";
      // FakeInComment
      let _ = (x, RealOpA);
    }
  "###;

  assert_eq!(
    extract_concrete_http_operations(sample),
    vec![String::from("RealOpA"), String::from("RealOpB")]
  );
  let fns = extract_fn_body_idents(sample);
  let body = fns.get("sample_tier").expect("sample_tier extracted");
  assert!(body.contains("RealOpA"));
  assert!(!body.contains("RealOpB"));
  assert!(!body.contains("FakeInString"));
  assert!(!body.contains("FakeInComment"));
}

#[test]
fn every_http_operation_is_classified_and_public_reads_exercised_in_live_wire() {
  let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
  let workspace_root = crate_dir
    .parent()
    .expect("varcurl crate lives under workspace root");
  let http_dir = workspace_root
    .join("varcurl-proto")
    .join("src")
    .join("http");
  assert!(
    http_dir.is_dir(),
    "expected varcurl-proto http directory at {}",
    http_dir.display()
  );

  // 1. Discover every concrete `impl HttpOperation for <Name>` across varcurl-proto/src/http.
  let mut http_files = Vec::new();
  collect_rs_files(&http_dir, &mut http_files);
  http_files.sort();
  assert!(!http_files.is_empty(), "no .rs files found in http_dir");

  let mut discovered = BTreeSet::new();
  for path in &http_files {
    let src = fs::read_to_string(path)
      .unwrap_or_else(|err| panic!("failed to read {}: {err}", path.display()));
    for op in extract_concrete_http_operations(&src) {
      assert!(
        discovered.insert(op.clone()),
        "duplicate HttpOperation impl discovered for `{op}`"
      );
    }
  }
  assert!(
    discovered.len() >= 17,
    "expected at least 17 HttpOperation impls, discovered {}",
    discovered.len()
  );

  // 2. Verify all three lists are duplicate-free, pairwise disjoint, carry non-empty exclusion
  //    reasons, and partition `discovered` exhaustively (zero missing, zero stale).
  let mut public_set = BTreeSet::new();
  for &op in LIVE_PUBLIC_READ_OPS {
    assert!(
      public_set.insert(op.to_owned()),
      "duplicate entry `{op}` in LIVE_PUBLIC_READ_OPS"
    );
  }

  let mut account_set = BTreeSet::new();
  for &op in ACCOUNT_REQUIRED_OPS {
    assert!(
      account_set.insert(op.to_owned()),
      "duplicate entry `{op}` in ACCOUNT_REQUIRED_OPS"
    );
    assert!(
      !public_set.contains(op),
      "`{op}` listed in both LIVE_PUBLIC_READ_OPS and ACCOUNT_REQUIRED_OPS"
    );
  }

  let mut excluded_set = BTreeSet::new();
  for &(op, reason) in EXCLUDED_OPS {
    assert!(
      !reason.trim().is_empty(),
      "excluded operation `{op}` must carry a non-empty reason"
    );
    assert!(
      excluded_set.insert(op.to_owned()),
      "duplicate entry `{op}` in EXCLUDED_OPS"
    );
    assert!(
      !public_set.contains(op),
      "`{op}` listed in both LIVE_PUBLIC_READ_OPS and EXCLUDED_OPS"
    );
    assert!(
      !account_set.contains(op),
      "`{op}` listed in both ACCOUNT_REQUIRED_OPS and EXCLUDED_OPS"
    );
  }

  let mut classified = BTreeSet::new();
  classified.extend(public_set.iter().cloned());
  classified.extend(account_set.iter().cloned());
  classified.extend(excluded_set.iter().cloned());

  let missing: Vec<&String> = discovered.difference(&classified).collect();
  let stale: Vec<&String> = classified.difference(&discovered).collect();
  assert!(
    missing.is_empty() && stale.is_empty(),
    "HttpOperation classification mismatch:\n  missing from lists: {missing:?}\n  stale in lists: {stale:?}"
  );

  // 3. Parse `varcurl/tests/live_wire.rs` and assert every public read op is exercised in both
  //    sync (`ureq`) and async (`reqwest`) Tier 0 function bodies, while no account-required or
  //    excluded op is ever referenced in any function body.
  let live_wire_path = crate_dir.join("tests").join("live_wire.rs");
  let live_wire_src = fs::read_to_string(&live_wire_path)
    .unwrap_or_else(|err| panic!("failed to read {}: {err}", live_wire_path.display()));
  let fn_bodies = extract_fn_body_idents(&live_wire_src);

  for tier_fn in [
    "tier0_public_rest_strict_serde",
    "tier0_public_rest_async_strict_serde",
  ] {
    let body = fn_bodies
      .get(tier_fn)
      .unwrap_or_else(|| panic!("missing expected Tier 0 function `{tier_fn}` in live_wire.rs"));
    let missing_ops: Vec<&str> = LIVE_PUBLIC_READ_OPS
      .iter()
      .copied()
      .filter(|&op| !body.contains(op))
      .collect();
    assert!(
      missing_ops.is_empty(),
      "LIVE_PUBLIC_READ_OPS entries not referenced in `{tier_fn}`: {missing_ops:?}"
    );
  }

  let mut all_live_fn_idents = BTreeSet::new();
  for idents in fn_bodies.values() {
    all_live_fn_idents.extend(idents.iter().cloned());
  }
  for &op in ACCOUNT_REQUIRED_OPS {
    assert!(
      !all_live_fn_idents.contains(op),
      "account-required operation `{op}` must not be called in zero-secret tests/live_wire.rs"
    );
  }
  for &(op, _) in EXCLUDED_OPS {
    assert!(
      !all_live_fn_idents.contains(op),
      "excluded mutating operation `{op}` must not be called in tests/live_wire.rs"
    );
  }
}
