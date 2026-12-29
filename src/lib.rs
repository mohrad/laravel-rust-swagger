//! Lightweight, L5-Swagger-inspired, code-first OpenAPI and Swagger UI integration
//! for [`laravel-rust`](https://crates.io/crates/laravel-rust) `0.7`.
//!
//! Exports [`prelude`] (`#[LRS::path(...)]`, `#[derive(ToSchema)]`, [`lrs_doc!`],
//! [`SwaggerServiceProvider`], [`SwaggerConfig`]) backed by a bundled
//! [`utoipa`] `6.0` re-export, so apps only need `laravel-rust-swagger` in
//! `Cargo.toml`.
//!
//! # Quickstart
//!
//! Register [`SwaggerServiceProvider`] in `src/app.rs` to serve Swagger UI at
//! `/api/documentation` (loading Swagger UI v5 assets from the `unpkg.com` CDN)
//! and the OpenAPI JSON spec at `/api/documentation/openapi.json`:
//!
//! ```no_run
//! use laravel::Application;
//! use laravel_rust_swagger::prelude::*;
//!
//! #[derive(ToSchema)]
//! struct Pet {
//!     id: u64,
//!     name: String,
//! }
//!
//! #[LRS::path(
//!     get,
//!     path = "/api/pets",
//!     responses((status = 200, description = "List pets", body = [Pet]))
//! )]
//! async fn list_pets() {}
//!
//! lrs_doc! {
//!     ApiDoc,
//!     paths: [list_pets],
//!     schemas: [Pet],
//! }
//!
//! let _app = Application::configure()
//!     .with_providers(|providers| {
//!         providers.add(SwaggerServiceProvider::from_openapi::<ApiDoc>());
//!     })
//!     .create();
//! ```
//!
//! Set `SWAGGER_ENABLED=false` in production to disable both endpoints (`404`).
//! See [`SwaggerConfig`] for all `SWAGGER_*` environment variables, and use
//! `#[derive(OpenApi)]` directly when you need advanced attributes such as
//! `servers`, `security`, or `tags`.
//!
//! # Manual route registration
//!
//! To mount Swagger UI inside a route group or attach custom middleware, use
//! [`register_routes`] or [`SwaggerRouterExt::swagger`] on
//! [`laravel::routing::Router`]:
//!
//! ```no_run
//! use laravel::routing::Router;
//! use laravel_rust_swagger::prelude::*;
//!
//! #[derive(OpenApi)]
//! #[openapi(info(title = "My API", version = "1.0.0"))]
//! struct ApiDoc;
//!
//! fn routes(route: &mut Router) {
//!     let config = SwaggerConfig::from_env();
//!     route.swagger(ApiDoc::openapi(), &config);
//! }
//! ```

#![warn(missing_docs)]

mod config;
mod document;
pub mod handlers;
mod provider;
mod routing;

pub use crate::config::{DEFAULT_JSON_ROUTE, DEFAULT_ROUTE, SwaggerConfig};
pub use crate::document::{SwaggerDocument, render_swagger_ui};
pub use crate::provider::SwaggerServiceProvider;
pub use crate::routing::{SwaggerRouterExt, register_routes};
pub use utoipa;
/// Short alias for [`utoipa`] so handlers can use `#[LRS::path(...)]`.
pub use utoipa as LRS;

/// Declares an OpenAPI document struct without manually writing
/// `#[derive(OpenApi)]` and `#[openapi(...)]`.
///
/// Works seamlessly with `use laravel_rust_swagger::prelude::*;` (no direct
/// `utoipa` dependency needed). Supports optional visibility (such as `pub`),
/// optional doc comments/attributes, optional `schemas: [...]`, and trailing
/// commas.
///
/// For advanced OpenAPI customization (such as security schemes, tags, or
/// custom `info(...)` attributes), you can still write `#[derive(OpenApi)]`
/// directly.
///
/// # Examples
///
/// With paths and schemas:
///
/// ```no_run
/// use laravel_rust_swagger::prelude::*;
///
/// #[derive(ToSchema)]
/// pub struct DemoItem {
///     pub id: u64,
/// }
///
/// #[LRS::path(
///     get,
///     path = "/api/demo",
///     responses((status = 200, description = "Show demo item", body = DemoItem))
/// )]
/// pub async fn show() {}
///
/// lrs_doc! {
///     pub ApiDoc,
///     paths: [show],
///     schemas: [DemoItem],
/// }
/// ```
///
/// Without `schemas`:
///
/// ```no_run
/// use laravel_rust_swagger::prelude::*;
///
/// #[LRS::path(
///     get,
///     path = "/api/health",
///     responses((status = 200, description = "OK"))
/// )]
/// pub async fn health() {}
///
/// lrs_doc! {
///     HealthDoc,
///     paths: [health],
/// }
/// ```
#[macro_export]
macro_rules! lrs_doc {
    (
        $(#[$meta:meta])*
        $vis:vis $name:ident,
        paths: [$($path:path),* $(,)?],
        schemas: [$($schema:ty),* $(,)?] $(,)?
    ) => {
        $(#[$meta])*
        #[derive(::core::fmt::Debug, $crate::utoipa::OpenApi)]
        #[openapi(
            paths($($path),*),
            components(schemas($($schema),*))
        )]
        $vis struct $name;
    };
    (
        $(#[$meta:meta])*
        $vis:vis $name:ident,
        paths: [$($path:path),* $(,)?] $(,)?
    ) => {
        $(#[$meta])*
        #[derive(::core::fmt::Debug, $crate::utoipa::OpenApi)]
        #[openapi(paths($($path),*))]
        $vis struct $name;
    };
}

/// Convenience re-exports for single-import usage with `laravel-rust-swagger`
/// and [`utoipa`] macros (`lrs_doc!`, `#[LRS::path(...)]`, `OpenApi`,
/// `ToSchema`, etc.).
///
/// Importing `use laravel_rust_swagger::prelude::*;` brings [`lrs_doc`],
/// [`LRS`], and [`utoipa`] into scope so `lrs_doc!`, `#[LRS::path(...)]`,
/// `#[derive(OpenApi)]`, and `#[derive(ToSchema)]` work seamlessly without
/// adding `utoipa` to `Cargo.toml`.
pub mod prelude {
    pub use crate::{
        DEFAULT_JSON_ROUTE, DEFAULT_ROUTE, SwaggerConfig, SwaggerDocument, SwaggerRouterExt,
        SwaggerServiceProvider, lrs_doc, register_routes,
    };
    /// Short alias for [`utoipa`] so handlers can use `#[LRS::path(...)]`.
    pub use utoipa as LRS;
    pub use utoipa::{self, IntoParams, IntoResponses, OpenApi, ToResponse, ToSchema, path};
}
