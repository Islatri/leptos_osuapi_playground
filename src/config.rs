//! Build-time configuration for deployment-specific endpoints.
//!
//! Values can be overridden when building the WASM bundle. Rebuild after
//! changing them because they are compiled into the application.

pub const DEFAULT_CLIENT_ID: &str = "45458";
pub const DEFAULT_OAUTH_REDIRECT_URI: &str = "https://osynic-oauth.deno.dev/callback";
pub const DEFAULT_PROXY_URL: &str = "https://osynic-cors-proxy.hakochest.deno.net/";

fn non_empty(value: Option<&'static str>, fallback: &'static str) -> &'static str {
    value
        .filter(|candidate| !candidate.is_empty())
        .unwrap_or(fallback)
}

pub fn client_id() -> &'static str {
    non_empty(option_env!("OSYNIC_OSU_CLIENT_ID"), DEFAULT_CLIENT_ID)
}

pub fn oauth_redirect_uri() -> &'static str {
    non_empty(
        option_env!("OSYNIC_OSU_OAUTH_REDIRECT_URI"),
        DEFAULT_OAUTH_REDIRECT_URI,
    )
}

pub fn proxy_url() -> &'static str {
    non_empty(option_env!("OSYNIC_OSU_PROXY_URL"), DEFAULT_PROXY_URL)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fallback_is_used_for_missing_or_empty_values() {
        assert_eq!(non_empty(None, "fallback"), "fallback");
        assert_eq!(non_empty(Some(""), "fallback"), "fallback");
        assert_eq!(non_empty(Some("override"), "fallback"), "override");
    }

    #[test]
    fn default_endpoints_are_https_urls() {
        assert!(DEFAULT_OAUTH_REDIRECT_URI.starts_with("https://"));
        assert!(DEFAULT_PROXY_URL.starts_with("https://"));
        assert!(!DEFAULT_CLIENT_ID.is_empty());
    }
}
