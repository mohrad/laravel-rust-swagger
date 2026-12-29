use laravel::config::Env;

/// Default URI path for the Swagger UI page.
pub const DEFAULT_ROUTE: &str = "/api/documentation";

/// Default URI path for the OpenAPI JSON specification.
pub const DEFAULT_JSON_ROUTE: &str = "/api/documentation/openapi.json";

/// Configuration for OpenAPI specification and Swagger UI routes.
///
/// Read from the environment with [`SwaggerConfig::from_env`] or
/// [`SwaggerConfig::from_laravel_env`], or construct programmatically and
/// customize with the `with_*` builder methods.
///
/// # Environment Variables
///
/// | Variable | Default | Description |
/// | --- | --- | --- |
/// | `SWAGGER_ENABLED` | `true` | Enables or disables route registration (`false`/`0`/`no`/`off` to disable) |
/// | `SWAGGER_ROUTE` | `/api/documentation` | URI path serving the Swagger UI HTML page |
/// | `SWAGGER_JSON_ROUTE` | `/api/documentation/openapi.json` | URI path serving the OpenAPI JSON spec |
/// | `SWAGGER_TITLE` | *(none)* | Optional override for `info.title` and the HTML `<title>` |
/// | `SWAGGER_VERSION` | *(none)* | Optional override for `info.version` |
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwaggerConfig {
    /// Whether Swagger UI and OpenAPI JSON routes are enabled.
    pub enabled: bool,
    /// URI path serving the Swagger UI HTML page.
    pub route: String,
    /// URI path serving the OpenAPI JSON specification.
    pub json_route: String,
    /// Optional override for the OpenAPI document's `info.title`.
    pub title: Option<String>,
    /// Optional override for the OpenAPI document's `info.version`.
    pub version: Option<String>,
}

impl Default for SwaggerConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            route: DEFAULT_ROUTE.to_owned(),
            json_route: DEFAULT_JSON_ROUTE.to_owned(),
            title: None,
            version: None,
        }
    }
}

impl SwaggerConfig {
    /// Reads Swagger configuration from the current process environment and `.env`.
    ///
    /// Swagger is enabled by default (`enabled = true`) regardless of `APP_ENV`
    /// when `SWAGGER_ENABLED` is unset or empty. Set `SWAGGER_ENABLED=false`
    /// (or `0`, `no`, `off`) to disable it, for example in production.
    #[must_use]
    pub fn from_env() -> Self {
        Self::from_laravel_env(&Env::from_process())
    }

    /// Reads Swagger configuration from a [`laravel::config::Env`] source.
    ///
    /// This is used internally by [`crate::SwaggerServiceProvider`] and is useful
    /// in tests with [`Env::from_iter`] without mutating process-wide environment
    /// variables.
    #[must_use]
    pub fn from_laravel_env(env: &Env) -> Self {
        let enabled = env.get::<bool>("SWAGGER_ENABLED").unwrap_or(true);

        let route = env.get::<String>("SWAGGER_ROUTE").map_or_else(
            || DEFAULT_ROUTE.to_owned(),
            |value| normalize_route(&value, DEFAULT_ROUTE),
        );

        let json_route = env.get::<String>("SWAGGER_JSON_ROUTE").map_or_else(
            || DEFAULT_JSON_ROUTE.to_owned(),
            |value| normalize_route(&value, DEFAULT_JSON_ROUTE),
        );

        let title = non_empty(env.get::<String>("SWAGGER_TITLE"));
        let version = non_empty(env.get::<String>("SWAGGER_VERSION"));

        Self {
            enabled,
            route,
            json_route,
            title,
            version,
        }
    }

    /// Sets whether Swagger routes are enabled.
    #[must_use]
    pub fn with_enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Sets the URI path for the Swagger UI page.
    #[must_use]
    pub fn with_route(mut self, route: impl Into<String>) -> Self {
        self.route = normalize_route(&route.into(), DEFAULT_ROUTE);
        self
    }

    /// Sets the URI path for the OpenAPI JSON specification.
    #[must_use]
    pub fn with_json_route(mut self, json_route: impl Into<String>) -> Self {
        self.json_route = normalize_route(&json_route.into(), DEFAULT_JSON_ROUTE);
        self
    }

    /// Sets an override for `info.title` on the served OpenAPI specification.
    #[must_use]
    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.title = non_empty(Some(title.into()));
        self
    }

    /// Sets an override for `info.version` on the served OpenAPI specification.
    #[must_use]
    pub fn with_version(mut self, version: impl Into<String>) -> Self {
        self.version = non_empty(Some(version.into()));
        self
    }

    pub(crate) fn normalized_route(&self) -> String {
        normalize_route(&self.route, DEFAULT_ROUTE)
    }

    pub(crate) fn normalized_json_route(&self) -> String {
        normalize_route(&self.json_route, DEFAULT_JSON_ROUTE)
    }
}

fn non_empty(value: Option<String>) -> Option<String> {
    value
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty())
}

fn normalize_route(path: &str, default: &str) -> String {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return default.to_owned();
    }

    let without_trailing = trimmed.trim_end_matches('/');
    if without_trailing.is_empty() {
        return "/".to_owned();
    }

    if without_trailing.starts_with('/') {
        without_trailing.to_owned()
    } else {
        format!("/{without_trailing}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_enabled_regardless_of_app_env() {
        let default_config = SwaggerConfig::default();
        assert!(default_config.enabled);
        assert_eq!(default_config.route, DEFAULT_ROUTE);
        assert_eq!(default_config.json_route, DEFAULT_JSON_ROUTE);
        assert_eq!(default_config.title, None);
        assert_eq!(default_config.version, None);

        let empty = SwaggerConfig::from_laravel_env(&Env::default());
        assert_eq!(empty, default_config);

        for app_env in ["local", "dev", "development", "staging", "production"] {
            let config = SwaggerConfig::from_laravel_env(&Env::from_iter([("APP_ENV", app_env)]));
            assert!(config.enabled, "expected enabled for APP_ENV={app_env}");
        }

        let blank_flag = SwaggerConfig::from_laravel_env(&Env::from_iter([
            ("APP_ENV", "production"),
            ("SWAGGER_ENABLED", ""),
        ]));
        assert!(blank_flag.enabled);
    }

    #[test]
    fn explicit_swagger_enabled_can_disable_or_enable() {
        for value in ["false", "FALSE", "0", "no", "NO", "off", "OFF"] {
            let config = SwaggerConfig::from_laravel_env(&Env::from_iter([
                ("APP_ENV", "local"),
                ("SWAGGER_ENABLED", value),
            ]));
            assert!(
                !config.enabled,
                "expected disabled for SWAGGER_ENABLED={value}"
            );
        }

        for value in ["true", "TRUE", "1", "yes", "on"] {
            let config = SwaggerConfig::from_laravel_env(&Env::from_iter([
                ("APP_ENV", "production"),
                ("SWAGGER_ENABLED", value),
            ]));
            assert!(
                config.enabled,
                "expected enabled for SWAGGER_ENABLED={value}"
            );
        }
    }

    #[test]
    fn reads_custom_routes_and_metadata_overrides() {
        let config = SwaggerConfig::from_laravel_env(&Env::from_iter([
            ("SWAGGER_ENABLED", "1"),
            ("SWAGGER_ROUTE", "docs/"),
            ("SWAGGER_JSON_ROUTE", "/docs/spec.json/"),
            ("SWAGGER_TITLE", "  Billing API  "),
            ("SWAGGER_VERSION", " 2.1.0 "),
        ]));

        assert!(config.enabled);
        assert_eq!(config.route, "/docs");
        assert_eq!(config.json_route, "/docs/spec.json");
        assert_eq!(config.title.as_deref(), Some("Billing API"));
        assert_eq!(config.version.as_deref(), Some("2.1.0"));
    }

    #[test]
    fn blank_overrides_fall_back_cleanly() {
        let config = SwaggerConfig::from_laravel_env(&Env::from_iter([
            ("SWAGGER_ROUTE", "   "),
            ("SWAGGER_JSON_ROUTE", ""),
            ("SWAGGER_TITLE", "   "),
            ("SWAGGER_VERSION", ""),
        ]));

        assert_eq!(config.route, DEFAULT_ROUTE);
        assert_eq!(config.json_route, DEFAULT_JSON_ROUTE);
        assert_eq!(config.title, None);
        assert_eq!(config.version, None);
    }

    #[test]
    fn builder_methods_normalize_routes_and_set_fields() {
        let config = SwaggerConfig::default()
            .with_enabled(true)
            .with_route("api/docs/")
            .with_json_route("api/docs/openapi.json/")
            .with_title("Orders API")
            .with_version("3.0.0");

        assert!(config.enabled);
        assert_eq!(config.route, "/api/docs");
        assert_eq!(config.json_route, "/api/docs/openapi.json");
        assert_eq!(config.title.as_deref(), Some("Orders API"));
        assert_eq!(config.version.as_deref(), Some("3.0.0"));
    }

    #[test]
    fn from_env_reads_process_environment_without_panicking() {
        let config = SwaggerConfig::from_env();
        assert!(config.route.starts_with('/'));
        assert!(config.json_route.starts_with('/'));
    }
}
