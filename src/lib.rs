//! Lightweight, L5-Swagger-inspired, code-first OpenAPI and Swagger UI integration
//! for [`laravel-rust`](https://crates.io/crates/laravel-rust) `0.7`, built on
//! [`utoipa`](https://crates.io/crates/utoipa).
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
//! use laravel_rust_swagger::SwaggerServiceProvider;
//! use utoipa::OpenApi;
//!
//! #[derive(OpenApi)]
//! #[openapi(info(title = "My API", version = "1.0.0"))]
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
//! use laravel_rust_swagger::{SwaggerConfig, SwaggerRouterExt};
//! use utoipa::OpenApi;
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
