use std::sync::Arc;

use laravel::http::IntoMiddleware;
use laravel::routing::{Params, Router};
use utoipa::openapi::OpenApi;

use crate::assets::{asset_response, assets_route_pattern};
use crate::config::SwaggerConfig;
use crate::document::SwaggerDocument;

/// Registers the Swagger UI, OpenAPI JSON, and embedded Swagger UI asset routes
/// on a [`Router`].
///
/// When `config.enabled` is `false`, nothing is registered so requests to the
/// configured paths receive `404`.
///
/// Use this helper directly inside a route file or group (for example, to attach
/// authentication middleware), or use [`SwaggerRouterExt::swagger`] /
/// [`SwaggerRouterExt::swagger_with_middleware`] for fluent chaining.
pub fn register_routes(route: &mut Router, openapi: OpenApi, config: &SwaggerConfig) {
    if !config.enabled {
        return;
    }

    let ui_route = config.normalized_route();
    let json_route = config.normalized_json_route();
    let assets_route = assets_route_pattern(&ui_route);
    let document = Arc::new(SwaggerDocument::new(openapi, config));

    let ui_document = Arc::clone(&document);
    route.get(&ui_route, move || {
        let document = Arc::clone(&ui_document);
        async move { document.ui_response() }
    });

    route.get(&json_route, move || {
        let document = Arc::clone(&document);
        async move { document.json_response() }
    });

    route.get(&assets_route, async |Params(file): Params<String>| {
        asset_response(&file)
    });
}

/// Extension trait adding [`swagger`](Self::swagger) and
/// [`swagger_with_middleware`](Self::swagger_with_middleware) to
/// [`laravel::routing::Router`].
pub trait SwaggerRouterExt {
    /// Registers the Swagger UI, OpenAPI JSON, and asset routes on this router
    /// when `config.enabled` is `true`.
    fn swagger(&mut self, openapi: OpenApi, config: &SwaggerConfig) -> &mut Self;

    /// Registers the Swagger UI, OpenAPI JSON, and asset routes wrapped in
    /// `middleware` when `config.enabled` is `true`.
    fn swagger_with_middleware(
        &mut self,
        openapi: OpenApi,
        config: &SwaggerConfig,
        middleware: impl IntoMiddleware,
    ) -> &mut Self;
}

impl SwaggerRouterExt for Router {
    fn swagger(&mut self, openapi: OpenApi, config: &SwaggerConfig) -> &mut Self {
        register_routes(self, openapi, config);
        self
    }

    fn swagger_with_middleware(
        &mut self,
        openapi: OpenApi,
        config: &SwaggerConfig,
        middleware: impl IntoMiddleware,
    ) -> &mut Self {
        self.middleware(middleware).group(|route| {
            register_routes(route, openapi, config);
        });
        self
    }
}
