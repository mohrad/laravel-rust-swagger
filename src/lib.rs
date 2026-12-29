//! Lightweight, L5-Swagger-inspired, code-first OpenAPI and Swagger UI integration
//! for [`laravel-rust`](https://crates.io/crates/laravel-rust) `0.7`, built on
//! [`utoipa`](https://crates.io/crates/utoipa).
//!
//! This crate re-exports [`utoipa`] (and a short [`LRS`] alias) with the
//! `macros` feature enabled so applications only need `laravel-rust-swagger` in
//! `Cargo.toml`—no separate `utoipa` dependency is required.
//!
//! # Quickstart with [`SwaggerServiceProvider`]
//!
//! Register [`SwaggerServiceProvider`] in `src/app.rs` to automatically load
//! [`SwaggerConfig`] from the environment and expose both the OpenAPI JSON
//! document and Swagger UI routes (enabled by default; set
//! `SWAGGER_ENABLED=false` to disable in production):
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
//! #[derive(OpenApi)]
//! #[openapi(
//!     paths(list_pets),
//!     components(schemas(Pet)),
//!     info(title = "My API", version = "1.0.0")
//! )]
//! struct ApiDoc;
//!
//! let _app = Application::configure()
//!     .with_providers(|providers| {
//!         providers.add(SwaggerServiceProvider::from_openapi::<ApiDoc>());
//!     })
//!     .create();
//! ```
//!
//! # Manual route registration
//!
//! To mount Swagger UI inside a specific route group or attach custom middleware,
//! use [`register_routes`] or the [`SwaggerRouterExt`] extension trait on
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

/// Convenience re-exports for single-import usage with `laravel-rust-swagger`
/// and [`utoipa`] macros (`#[LRS::path(...)]`, `OpenApi`, `ToSchema`, etc.).
///
/// Importing `use laravel_rust_swagger::prelude::*;` brings both [`LRS`] and
/// [`utoipa`] into scope so `#[LRS::path(...)]`, `#[derive(OpenApi)]`, and
/// `#[derive(ToSchema)]` work seamlessly without adding `utoipa` to `Cargo.toml`.
pub mod prelude {
    pub use crate::{
        DEFAULT_JSON_ROUTE, DEFAULT_ROUTE, SwaggerConfig, SwaggerDocument, SwaggerRouterExt,
        SwaggerServiceProvider, register_routes,
    };
    /// Short alias for [`utoipa`] so handlers can use `#[LRS::path(...)]`.
    pub use utoipa as LRS;
    pub use utoipa::{self, IntoParams, IntoResponses, OpenApi, ToResponse, ToSchema, path};
}
