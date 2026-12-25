// apikey.fan 官方域名与旧域名兼容映射。

pub const APIKEY_FUN_PROVIDER_BASE_URL: &str = "";
pub const APIKEY_FUN_LEGACY_PROVIDER_BASE_URL: &str = "https://api.apikey.fun/v1";

// Preserve user-configured provider addresses; the fork has no sponsored default.
pub fn normalize_legacy_apikey_fun_url(_raw: &str) -> Option<String> {
    None
}

pub fn resolve(_raw: &str) -> Option<String> { None }

pub fn normalize_legacy_website(_raw: &str) -> Option<String> { None }
