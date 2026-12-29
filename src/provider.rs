use std::fmt;

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::http::{IntoMiddleware, MiddlewareGroup};
use utoipa::openapi::OpenApi;

use crate::assets::assets_route_pattern;
use crate::config::SwaggerConfig;
use crate::document::SwaggerDocument;
use crate::handlers;

/// Service provider that registers [`SwaggerConfig`], [`SwaggerDocument`], and
/// the Swagger UI / OpenAPI JSON routes in a `laravel-rust` application.
///
/// By default, [`SwaggerServiceProvider::new`] loads [`SwaggerConfig`] from the
/// application's environment during [`ServiceProvider::config`], so consuming
/// applications can still override settings in `Application::configure().with_config(...)`.
///
/// When [`SwaggerConfig::enabled`] is `false`, no routes are registered and
/// requests to the configured paths return `404`.
#[derive(Clone)]
pub struct SwaggerServiceProvider {
    openapi: OpenApi,
    config: Option<SwaggerConfig>,
    middleware: MiddlewareGroup,
}

impl SwaggerServiceProvider {
    /// Creates a provider serving `openapi` using configuration loaded from the
    /// environment.
    #[must_use]
    pub fn new(openapi: OpenApi) -> Self {
        Self {
            openapi,
            config: None,
            middleware: MiddlewareGroup::new(),
        }
    }

    /// Creates a provider from any type implementing [`utoipa::OpenApi`].
    #[must_use]
    pub fn from_openapi<T: utoipa::OpenApi>() -> Self {
        Self::new(T::openapi())
    }

    /// Creates a provider using an explicit [`SwaggerConfig`] instead of reading
    /// from the environment.
    #[must_use]
    pub fn with_config(openapi: OpenApi, config: SwaggerConfig) -> Self {
        Self {
            openapi,
            config: Some(config),
            middleware: MiddlewareGroup::new(),
        }
    }

    /// Attaches middleware to the Swagger UI, OpenAPI JSON, and embedded asset
    /// routes registered by this provider.
    ///
    /// May be called multiple times to stack middleware in registration order.
    #[must_use]
    pub fn middleware(mut self, middleware: impl IntoMiddleware) -> Self {
        self.middleware.append(middleware);
        self
    }
}

impl ServiceProvider for SwaggerServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        let swagger = self
            .config
            .clone()
            .unwrap_or_else(|| SwaggerConfig::from_laravel_env(env));

        config.set(swagger);
    }

    fn register(&self, app: &mut Registrar) {
        let config = app.config().section::<SwaggerConfig>().clone();
        if !config.enabled {
            return;
        }

        let ui_route = config.normalized_route();
        let json_route = config.normalized_json_route();
        let assets_route = assets_route_pattern(&ui_route);
        let document = SwaggerDocument::new(self.openapi.clone(), &config);
        let middleware = self.middleware.clone();

        app.instance(document);
        app.routing().routes(move |route| {
            if middleware.is_empty() {
                route.get(&ui_route, handlers::ui);
                route.get(&json_route, handlers::openapi_json);
                route.get(&assets_route, handlers::asset);
            } else {
                route.middleware(middleware).group(|route| {
                    route.get(&ui_route, handlers::ui);
                    route.get(&json_route, handlers::openapi_json);
                    route.get(&assets_route, handlers::asset);
                });
            }
        });
    }
}

impl fmt::Debug for SwaggerServiceProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let middleware: Vec<_> = self.middleware.names().collect();

        f.debug_struct("SwaggerServiceProvider")
            .field("title", &self.openapi.info.title)
            .field("version", &self.openapi.info.version)
            .field("config", &self.config)
            .field("middleware", &middleware)
            .finish()
    }
}
