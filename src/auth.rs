//! OAuth callback parsing and session freshness checks.
//!
//! These functions are deliberately independent of browser APIs so they can be
//! tested offline on the host target.

use osynic_osuapi::v2::model::oauth::structs::o_token::OToken;
use serde::{Deserialize, Serialize};

pub const TOKEN_STORAGE_KEY: &str = "osu_api_token";

/// Treat tokens as expired shortly before their advertised deadline.
const TOKEN_EXPIRY_SKEW_SECONDS: i64 = 60;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StoredOToken {
    #[serde(flatten)]
    pub token: OToken,
    pub stored_at: i64,
}

impl StoredOToken {
    pub fn new(token: OToken, stored_at: i64) -> Self {
        Self { token, stored_at }
    }
}

/// Result of inspecting the URL fragment returned by the OAuth provider.
#[derive(Debug)]
pub enum OAuthFragment {
    /// The fragment is not an OAuth callback (for example, an in-page anchor).
    NotOAuth,
    Token(OToken),
    Error(String),
}

/// Parse an OAuth implicit-flow fragment.
///
/// Values are decoded as `application/x-www-form-urlencoded`, matching the
/// format of the fragment returned by osu!'s authorization endpoint.
pub fn parse_oauth_fragment(fragment: &str) -> OAuthFragment {
    let fragment = fragment.trim().trim_start_matches('#');
    if fragment.is_empty() {
        return OAuthFragment::NotOAuth;
    }

    let mut access_token: Option<String> = None;
    let mut refresh_token: Option<String> = None;
    let mut expires_in: Option<String> = None;
    let mut token_type: Option<String> = None;
    let mut error: Option<String> = None;
    let mut error_description: Option<String> = None;
    let mut is_oauth = false;

    for part in fragment.split('&').filter(|part| !part.is_empty()) {
        let Some((raw_key, raw_value)) = part.split_once('=') else {
            continue;
        };
        let Ok(key) = decode_form_component(raw_key) else {
            return OAuthFragment::Error("OAuth callback contains invalid encoding".to_string());
        };
        let Ok(value) = decode_form_component(raw_value) else {
            return OAuthFragment::Error("OAuth callback contains invalid encoding".to_string());
        };

        match key.as_str() {
            "access_token" => {
                is_oauth = true;
                access_token = Some(value);
            }
            "refresh_token" => {
                is_oauth = true;
                refresh_token = Some(value);
            }
            "expires_in" => {
                is_oauth = true;
                expires_in = Some(value);
            }
            "token_type" => {
                is_oauth = true;
                token_type = Some(value);
            }
            "error" => {
                is_oauth = true;
                error = Some(value);
            }
            "error_description" => {
                is_oauth = true;
                error_description = Some(value);
            }
            _ => {}
        }
    }

    if !is_oauth {
        return OAuthFragment::NotOAuth;
    }

    if let Some(error_code) = error.filter(|value| !value.is_empty()) {
        let description = error_description.filter(|value| !value.is_empty());
        let message = match description {
            Some(description) => format!("{error_code}: {description}"),
            None => error_code,
        };
        return OAuthFragment::Error(format!("OAuth authorization failed: {message}"));
    }

    let Some(access_token) = access_token.filter(|value| !value.is_empty()) else {
        return OAuthFragment::Error("OAuth callback did not include an access token".to_string());
    };
    let Some(token_type) = token_type.filter(|value| !value.is_empty()) else {
        return OAuthFragment::Error("OAuth callback did not include a token type".to_string());
    };
    let Some(expires_in) = expires_in
        .and_then(|value| value.parse::<u32>().ok())
        .filter(|value| *value > 0)
    else {
        return OAuthFragment::Error(
            "OAuth callback included an invalid expires_in value".to_string(),
        );
    };

    OAuthFragment::Token(OToken {
        access_token,
        refresh_token: refresh_token.filter(|value| !value.is_empty()),
        expires_in,
        token_type,
    })
}

/// Return whether a token issued at `stored_at` is still usable at `now`.
///
/// Future timestamps and zero/negative lifetimes are rejected rather than
/// treated as long-lived sessions. `stored_at` and `now` are Unix seconds.
pub fn token_is_fresh(stored_at: i64, expires_in: u32, now: i64) -> bool {
    if expires_in == 0 || stored_at > now {
        return false;
    }
    let Some(elapsed) = now.checked_sub(stored_at) else {
        return false;
    };
    elapsed.saturating_add(TOKEN_EXPIRY_SKEW_SECONDS) < i64::from(expires_in)
}

pub fn stored_token_is_fresh(stored: &StoredOToken, now: i64) -> bool {
    token_is_fresh(stored.stored_at, stored.token.expires_in, now)
}

fn decode_form_component(raw: &str) -> Result<String, ()> {
    let bytes = raw.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;

    while index < bytes.len() {
        match bytes[index] {
            b'+' => {
                decoded.push(b' ');
                index += 1;
            }
            b'%' => {
                let Some(high) = bytes.get(index + 1).copied().and_then(hex_value) else {
                    return Err(());
                };
                let Some(low) = bytes.get(index + 2).copied().and_then(hex_value) else {
                    return Err(());
                };
                decoded.push((high << 4) | low);
                index += 3;
            }
            byte => {
                decoded.push(byte);
                index += 1;
            }
        }
    }

    String::from_utf8(decoded).map_err(|_| ())
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn token_from(fragment: &str) -> OToken {
        match parse_oauth_fragment(fragment) {
            OAuthFragment::Token(token) => token,
            other => panic!("expected token, got {other:?}"),
        }
    }

    fn error_from(fragment: &str) -> String {
        match parse_oauth_fragment(fragment) {
            OAuthFragment::Error(message) => message,
            other => panic!("expected error, got {other:?}"),
        }
    }

    #[test]
    fn parses_percent_encoded_values_and_plus_as_space() {
        let token = token_from(
            "#access_token=a%2Bb%3Dc%20d&refresh_token=r%2F1&expires_in=3600&token_type=Bearer&state=xyz",
        );

        assert_eq!(token.access_token, "a+b=c d");
        assert_eq!(token.refresh_token.as_deref(), Some("r/1"));
        assert_eq!(token.expires_in, 3600);
        assert_eq!(token.token_type, "Bearer");
    }

    #[test]
    fn empty_refresh_token_is_ignored() {
        let token =
            token_from("access_token=token&refresh_token=&expires_in=7200&token_type=Bearer");

        assert_eq!(token.refresh_token, None);
        assert_eq!(token.expires_in, 7200);
    }

    #[test]
    fn oauth_error_callbacks_are_surfaced_with_description() {
        let message =
            error_from("#error=access_denied&error_description=The+user+denied+the+request");

        assert!(message.contains("access_denied"));
        assert!(message.contains("The user denied the request"));
    }

    #[test]
    fn oauth_error_callbacks_without_description_are_surfaced() {
        assert!(error_from("error=invalid_request").contains("invalid_request"));
    }

    #[test]
    fn invalid_or_incomplete_token_callbacks_return_errors() {
        for fragment in [
            "access_token=token&expires_in=3600",
            "access_token=&expires_in=3600&token_type=Bearer",
            "access_token=token&expires_in=not-a-number&token_type=Bearer",
            "access_token=token&expires_in=0&token_type=Bearer",
            "access_token=token&token_type=",
        ] {
            match parse_oauth_fragment(fragment) {
                OAuthFragment::Error(_) => {}
                other => panic!("expected error for {fragment}, got {other:?}"),
            }
        }
    }

    #[test]
    fn invalid_percent_encoding_is_rejected() {
        for fragment in [
            "access_token=%&expires_in=3600&token_type=Bearer",
            "access_token=%GG&expires_in=3600&token_type=Bearer",
            "access_token=%FF&expires_in=3600&token_type=Bearer",
        ] {
            assert!(matches!(
                parse_oauth_fragment(fragment),
                OAuthFragment::Error(_)
            ));
        }
    }

    #[test]
    fn non_oauth_fragments_are_ignored() {
        assert!(matches!(parse_oauth_fragment(""), OAuthFragment::NotOAuth));
        assert!(matches!(
            parse_oauth_fragment("#v2-demo"),
            OAuthFragment::NotOAuth
        ));
        assert!(matches!(
            parse_oauth_fragment("state=only&unknown=value"),
            OAuthFragment::NotOAuth
        ));
    }

    #[test]
    fn expiry_rejects_future_timestamps_and_zero_lifetime() {
        assert!(!token_is_fresh(2000, 3600, 1999));
        assert!(!token_is_fresh(2000, 0, 2000));
    }

    #[test]
    fn expiry_observes_clock_skew_and_boundaries() {
        assert!(token_is_fresh(1000, 3600, 1000));
        assert!(token_is_fresh(1000, 3600, 4539));
        assert!(!token_is_fresh(1000, 3600, 4540));
        assert!(!token_is_fresh(1000, 3600, 5000));
    }

    #[test]
    fn stored_token_round_trips_and_checks_freshness() {
        let stored = StoredOToken::new(
            OToken {
                access_token: "access".to_string(),
                refresh_token: Some("refresh".to_string()),
                expires_in: 3600,
                token_type: "Bearer".to_string(),
            },
            1000,
        );
        let json = serde_json::to_string(&stored).expect("serialize stored token");
        let parsed: StoredOToken = serde_json::from_str(&json).expect("deserialize stored token");

        assert_eq!(parsed.token.access_token, "access");
        assert_eq!(parsed.token.refresh_token.as_deref(), Some("refresh"));
        assert_eq!(parsed.stored_at, 1000);
        assert!(stored_token_is_fresh(&parsed, 2000));
        assert!(!stored_token_is_fresh(&parsed, 5000));
    }

    #[test]
    fn stored_token_without_refresh_token_round_trips() {
        let stored = StoredOToken::new(
            OToken {
                access_token: "access".to_string(),
                refresh_token: None,
                expires_in: 3600,
                token_type: "Bearer".to_string(),
            },
            1000,
        );
        let json = serde_json::to_string(&stored).expect("serialize stored token");
        let parsed: StoredOToken = serde_json::from_str(&json).expect("deserialize stored token");

        assert_eq!(parsed.token.refresh_token, None);
    }
}
