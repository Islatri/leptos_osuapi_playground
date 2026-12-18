use leptos::prelude::*;
use leptos_fluent::tr;
use lucide_leptos::{ExternalLink, LogIn, LogOut, Star};
use std::sync::Arc;
use web_sys::{Storage, window};

use crate::auth::{
    OAuthFragment, StoredOToken, TOKEN_STORAGE_KEY, parse_oauth_fragment, stored_token_is_fresh,
};
use crate::config::{client_id, oauth_redirect_uri, proxy_url};
use osynic_osuapi::v2::model::oauth::structs::o_token::OToken;

fn local_storage() -> Option<Storage> {
    window()?.local_storage().ok().flatten()
}

fn session_storage() -> Option<Storage> {
    window()?.session_storage().ok().flatten()
}

fn now_unix_seconds() -> i64 {
    (js_sys::Date::now() / 1000.0).floor() as i64
}

fn clear_legacy_token() {
    if let Some(storage) = local_storage() {
        let _ = storage.remove_item(TOKEN_STORAGE_KEY);
    }
}

fn clear_session_token() {
    if let Some(storage) = session_storage() {
        let _ = storage.remove_item(TOKEN_STORAGE_KEY);
    }
}

fn read_stored_token() -> Option<StoredOToken> {
    let stored = session_storage()?
        .get_item(TOKEN_STORAGE_KEY)
        .ok()
        .flatten()?;
    serde_json::from_str(&stored).ok()
}

fn save_stored_token(token: &OToken) {
    let Some(storage) = session_storage() else {
        return;
    };
    let stored = StoredOToken::new(token.clone(), now_unix_seconds());
    if let Ok(serialized) = serde_json::to_string(&stored) {
        let _ = storage.set_item(TOKEN_STORAGE_KEY, &serialized);
    }
}

#[component]
pub fn OAuthPanel(
    on_token_changed: impl Fn(Option<OToken>) + 'static + Send + Sync,
) -> impl IntoView {
    let on_token_changed = Arc::new(on_token_changed);
    let (_token, set_token) = signal::<Option<OToken>>(None);
    let (error, set_error) = signal(String::new());
    let (is_authenticated, set_is_authenticated) = signal(false);

    // Initialize on mount. OAuth callbacks are processed before any restored
    // session so that an explicit error response always wins.
    Effect::new({
        let on_token_changed = on_token_changed.clone();
        move || {
            clear_legacy_token();

            let fragment = window()
                .and_then(|window| window.location().hash().ok())
                .unwrap_or_default();
            match parse_oauth_fragment(&fragment) {
                OAuthFragment::Token(callback_token) => {
                    if let Some(window) = window() {
                        let _ = window.location().set_hash("");
                    }
                    save_stored_token(&callback_token);
                    set_token.set(Some(callback_token.clone()));
                    set_is_authenticated.set(true);
                    set_error.set(String::new());
                    on_token_changed(Some(callback_token));
                    return;
                }
                OAuthFragment::Error(message) => {
                    if let Some(window) = window() {
                        let _ = window.location().set_hash("");
                    }
                    clear_session_token();
                    set_token.set(None);
                    set_is_authenticated.set(false);
                    set_error.set(message);
                    on_token_changed(None);
                    return;
                }
                OAuthFragment::NotOAuth => {}
            }

            if let Some(stored) = read_stored_token() {
                if stored_token_is_fresh(&stored, now_unix_seconds()) {
                    let restored = stored.token;
                    set_token.set(Some(restored.clone()));
                    set_is_authenticated.set(true);
                    set_error.set(String::new());
                    on_token_changed(Some(restored));
                } else {
                    clear_session_token();
                    set_token.set(None);
                    set_is_authenticated.set(false);
                    set_error
                        .set("Your OAuth session has expired. Please authorize again.".to_string());
                    on_token_changed(None);
                }
            }
        }
    });

    // Computed auth URL
    let auth_url = move || {
        let client_id = client_id();
        let redirect_uri = oauth_redirect_uri();
        if client_id.is_empty() || redirect_uri.is_empty() {
            return String::new();
        }

        let scopes = "public identify";
        format!(
            "https://osu.ppy.sh/oauth/authorize?client_id={}&redirect_uri={}&response_type=code&scope={}",
            js_sys::encode_uri_component(client_id),
            js_sys::encode_uri_component(redirect_uri),
            js_sys::encode_uri_component(scopes)
        )
    };

    let handle_auth = move |_| {
        let url = auth_url();
        if !url.is_empty() {
            if let Some(window) = window() {
                let _ = window.open_with_url_and_target(&url, "_blank");
            }
        }
    };

    view! {
        <div class="overflow-x-hidden h-full bg-gradient-to-br from-gray-50 via-gray-100 to-gray-50 dark:from-slate-950 dark:via-slate-900 dark:to-slate-950 text-gray-900 dark:text-slate-100">
            <div class="overflow-hidden fixed inset-0 pointer-events-none">
                <div class="absolute top-0 right-0 w-96 h-96 rounded-full bg-pink-500/5 dark:bg-cyan-500/5 blur-3xl"></div>
                <div class="absolute bottom-0 left-0 w-96 h-96 rounded-full bg-pink-500/5 dark:bg-cyan-500/5 blur-3xl"></div>
            </div>

            <div class="relative z-10">
                <div class="mb-4">
                    <div class="py-4 px-4 mx-auto max-w-7xl sm:px-6 lg:px-8">
                        <div class="flex justify-between items-center">
                            <div class="flex gap-3 items-center">
                                <div class="flex justify-center items-center w-10 h-10 bg-gradient-to-br from-pink-400 dark:from-pink-300 to-pink-600 dark:to-pink-500 rounded-lg">
                                    <Star size=20 color="white" />
                                </div>
                                <div>
                                    <h1 class="text-xl font-bold text-gray-900 dark:text-white">"osu!api V2 OAuth Panel"</h1>
                                    <p class="text-xs text-gray-600 dark:text-slate-400">
                                        "Authentication & Configuration"
                                    </p>
                                </div>
                            </div>
                            <Show
                                when=move || is_authenticated.get()
                                fallback=|| view! { <div></div> }
                            >
                                <div class="py-2 px-4 text-sm rounded border bg-green-100 dark:bg-green-800 border-green-300 dark:border-green-700 text-green-700 dark:text-green-300">
                                    "Authenticated"
                                </div>
                            </Show>
                        </div>
                    </div>
                </div>

                <h2 class="mb-4 text-3xl font-bold text-center text-pink-600 dark:text-pink-400">
                    {move || tr!("api-v2-demo-title-1")}
                </h2>
                <p class="mx-auto mb-2 max-w-2xl text-center text-gray-600 dark:text-gray-300">
                    {move || tr!("api-v2-demo-description-1")}
                </p>
                <p class="mx-auto mb-2 max-w-2xl text-center text-gray-600 dark:text-gray-300">
                    {move || tr!("api-v2-demo-description-2")}
                </p>
                <p class="mx-auto mb-2 max-w-3xl text-center text-gray-600 dark:text-gray-300">
                    {move || tr!("api-v2-demo-description-3")}
                    <a
                        href="https://osu.ppy.sh/home/account/edit"
                        target="_blank"
                        rel="noreferrer"
                        class="font-medium text-pink-600 transition-all duration-200 hover:text-pink-700"
                    >
                        {move || tr!("api-demo-account-settings")}
                    </a> {move || tr!("api-v2-demo-api-section")}
                </p>
                <p class="mx-auto mb-2 max-w-3xl text-center text-gray-600 dark:text-gray-300">
                    {move || tr!("api-v2-demo-description-4")}
                    <a
                        href="https://github.com/Islatri/deno_osynic_cors"
                        target="_blank"
                        rel="noreferrer"
                        class="font-medium text-pink-600 transition-all duration-200 hover:text-pink-700"
                    >
                        "CORS proxy reference implementation"
                    </a>
                </p>
                <p class="mx-auto mb-2 max-w-3xl text-center text-xs text-gray-500 dark:text-gray-400">
                    "Tokens are kept in sessionStorage for this tab only and expire with the advertised lifetime. This demo does not implement refresh-token exchange; authorize again when the session expires."
                </p>
                <div class="py-6 px-4 mx-auto max-w-7xl sm:px-6 lg:px-8">
                    <Show when=move || !error.get().is_empty()>
                        <div class="p-4 mb-6 text-sm text-red-700 dark:text-red-300 rounded-lg border bg-red-100 dark:bg-red-950/30 border-red-300 dark:border-red-900/50">
                            {error}
                        </div>
                    </Show>

                    <div class="p-6 rounded-lg border bg-white dark:bg-slate-800/50 border-gray-200 dark:border-slate-700/50">
                        <h2 class="flex gap-3 items-center mb-2 text-lg font-semibold text-gray-900 dark:text-white">
                            <LogIn size=20 />
                            "OAuth Configuration"
                        </h2>

                        <p class="mb-4 text-sm text-gray-600 dark:text-slate-400">
                            "These values are compiled into this deployment. Override them with build-time environment variables when self-hosting."
                        </p>

                        <div class="mb-8 grid grid-cols-1 md:grid-cols-2 gap-4">
                            <div>
                                <label class="block mb-2 text-sm font-medium text-gray-700 dark:text-slate-300">
                                    "Client ID"
                                </label>
                                <input
                                    type="text"
                                    readonly=true
                                    value=client_id
                                    class="py-2.5 px-4 w-full rounded-lg border bg-gray-50 dark:bg-slate-900 border-gray-300 dark:border-slate-700 text-gray-900 dark:text-slate-100"
                                />
                            </div>
                            <div>
                                <label class="block mb-2 text-sm font-medium text-gray-700 dark:text-slate-300">
                                    "Redirect URI"
                                </label>
                                <input
                                    type="text"
                                    readonly=true
                                    value=oauth_redirect_uri
                                    class="py-2.5 px-4 w-full rounded-lg border bg-gray-50 dark:bg-slate-900 border-gray-300 dark:border-slate-700 text-gray-900 dark:text-slate-100"
                                />
                            </div>
                            <div>
                                <label class="block mb-2 text-sm font-medium text-gray-700 dark:text-slate-300">
                                    "Proxy URL"
                                </label>
                                <input
                                    type="text"
                                    readonly=true
                                    value=proxy_url
                                    class="py-2.5 px-4 w-full rounded-lg border bg-gray-50 dark:bg-slate-900 border-gray-300 dark:border-slate-700 text-gray-900 dark:text-slate-100"
                                />
                            </div>
                        </div>

                        <div class="flex flex-col gap-3">
                            <Show
                                when=move || is_authenticated.get()
                                fallback=move || {
                                    view! {
                                        <button
                                            on:click=handle_auth
                                            disabled=move || auth_url().is_empty()
                                            class="flex flex-1 gap-2 justify-center items-center py-3 font-medium text-white bg-gradient-to-r from-pink-500 to-pink-600 dark:from-pink-400 dark:to-pink-500 rounded-lg transition-all hover:from-pink-600 hover:to-pink-700 dark:hover:from-pink-500 dark:hover:to-pink-600 disabled:cursor-not-allowed disabled:from-gray-400 dark:disabled:from-slate-600 disabled:to-gray-400 dark:disabled:to-slate-600"
                                        >
                                            <ExternalLink size=16 />
                                            "Authorize with osu!"
                                        </button>
                                        <p class="mt-3 text-xs text-center text-gray-600 dark:text-slate-400">
                                            "Click to authenticate. The authorization response is processed when you return to this tab."
                                        </p>
                                    }
                                }
                            >
                                <button
                                    on:click={
                                        let on_token_changed = on_token_changed.clone();
                                        move |_| {
                                            clear_session_token();
                                            clear_legacy_token();
                                            set_token.set(None);
                                            set_is_authenticated.set(false);
                                            set_error.set(String::new());
                                            on_token_changed(None);
                                        }
                                    }
                                    class="flex flex-1 gap-2 justify-center items-center py-3 text-sm text-red-700 dark:text-red-300 rounded-lg transition-all bg-red-100 dark:bg-red-900/30 hover:bg-red-200 dark:hover:bg-red-900/50"
                                >
                                    <LogOut size=16 />
                                    "End session"
                                </button>
                            </Show>
                        </div>

                        <Show when=move || is_authenticated.get()>
                            <p class="mt-3 text-xs text-center text-gray-600 dark:text-slate-400">
                                "You are authenticated and can now query user data in this browser session."
                            </p>
                        </Show>
                    </div>
                </div>
            </div>
        </div>
    }
}
