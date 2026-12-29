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
//! `/api/documentation` (with Swagger UI v5 assets bundled and served locally,
//! offline-ready with no external CDN) and the OpenAPI JSON spec at
//! `/api/documentation/openapi.json`:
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
//! See [`SwaggerConfig`] for all `SWAGGER_*` environment variables, and
//! [`lrs_doc!`] for optional `info`, `servers`, and `tags` configuration
//! (`#[derive(OpenApi)]` also remains available for any unmapped attribute).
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

mod assets;
mod config;
mod document;
pub mod handlers;
mod provider;
mod routing;

pub use crate::config::{DEFAULT_JSON_ROUTE, DEFAULT_ROUTE, SwaggerConfig};
pub use crate::document::{SwaggerDocument, render_swagger_ui, render_swagger_ui_with_assets};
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
/// optional doc comments/attributes, required `paths: [...]`, and optional
/// `schemas: [...]`, `info: (...)`, `servers: [...]`, and `tags: [...]` in any
/// order (with optional trailing commas).
///
/// For any unmapped OpenAPI attribute (such as `security` or `modifiers`),
/// `#[derive(OpenApi)]` remains available directly.
///
/// # Supported sections
///
/// - `paths: [handler_a, module::handler_b]` *(required)*
/// - `schemas: [TypeA, TypeB]` *(optional)*
/// - `info: (title = "...", version = "...", description = "...")` *(optional; all fields optional)*
/// - `servers: [("http://localhost:8000", "Local"), ...]` *(optional)*
/// - `tags: [("Demo", "Demo endpoints"), ...]` *(optional)*
///
/// # Examples
///
/// Minimal declaration (paths + schemas):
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
/// With `info`, `servers`, and `tags`:
///
/// ```no_run
/// use laravel_rust_swagger::prelude::*;
///
/// #[LRS::path(
///     get,
///     path = "/api/health",
///     tag = "System",
///     responses((status = 200, description = "OK"))
/// )]
/// pub async fn health() {}
///
/// lrs_doc! {
///     pub SystemDoc,
///     info: (title = "System API", version = "1.0.0"),
///     paths: [health],
///     servers: [
///         ("http://localhost:8000", "Local"),
///         ("https://api.example.com", "Production"),
///     ],
///     tags: [
///         ("System", "Health and status endpoints"),
///     ],
/// }
/// ```
///
/// Omitting `paths: [...]` is a compile error:
///
/// ```compile_fail
/// use laravel_rust_swagger::prelude::*;
///
/// lrs_doc! {
///     MissingPathsDoc,
///     info: (title = "Broken"),
/// }
/// ```
#[macro_export]
macro_rules! lrs_doc {
    (
        $(#[$meta:meta])*
        $vis:vis $name:ident,
        $($rest:tt)*
    ) => {
        $crate::lrs_doc!(@parse
            meta: [$(#[$meta])*],
            vis: [$vis],
            name: $name,
            has_paths: false,
            attrs: [],
            rest: [$($rest)*]
        );
    };

    (@parse
        meta: [$($meta:tt)*],
        vis: [$($vis:tt)*],
        name: $name:ident,
        has_paths: $has_paths:ident,
        attrs: [$($attrs:tt)*],
        rest: [paths: [$($path:path),* $(,)?] $(, $($rest:tt)*)?]
    ) => {
        $crate::lrs_doc!(@parse
            meta: [$($meta)*],
            vis: [$($vis)*],
            name: $name,
            has_paths: true,
            attrs: [$($attrs)* #[openapi(paths($($path),*))]],
            rest: [$($($rest)*)?]
        );
    };

    (@parse
        meta: [$($meta:tt)*],
        vis: [$($vis:tt)*],
        name: $name:ident,
        has_paths: $has_paths:ident,
        attrs: [$($attrs:tt)*],
        rest: [schemas: [$($schema:ty),* $(,)?] $(, $($rest:tt)*)?]
    ) => {
        $crate::lrs_doc!(@parse
            meta: [$($meta)*],
            vis: [$($vis)*],
            name: $name,
            has_paths: $has_paths,
            attrs: [$($attrs)* #[openapi(components(schemas($($schema),*)))]],
            rest: [$($($rest)*)?]
        );
    };

    (@parse
        meta: [$($meta:tt)*],
        vis: [$($vis:tt)*],
        name: $name:ident,
        has_paths: $has_paths:ident,
        attrs: [$($attrs:tt)*],
        rest: [info: ($($info:tt)*) $(, $($rest:tt)*)?]
    ) => {
        $crate::lrs_doc!(@parse
            meta: [$($meta)*],
            vis: [$($vis)*],
            name: $name,
            has_paths: $has_paths,
            attrs: [$($attrs)* #[openapi(info($($info)*))]],
            rest: [$($($rest)*)?]
        );
    };

    (@parse
        meta: [$($meta:tt)*],
        vis: [$($vis:tt)*],
        name: $name:ident,
        has_paths: $has_paths:ident,
        attrs: [$($attrs:tt)*],
        rest: [servers: [$(($url:expr, $desc:literal $(,)?)),* $(,)?] $(, $($rest:tt)*)?]
    ) => {
        $crate::lrs_doc!(@parse
            meta: [$($meta)*],
            vis: [$($vis)*],
            name: $name,
            has_paths: $has_paths,
            attrs: [$($attrs)* #[openapi(servers($((url = $url, description = $desc)),*))]],
            rest: [$($($rest)*)?]
        );
    };

    (@parse
        meta: [$($meta:tt)*],
        vis: [$($vis:tt)*],
        name: $name:ident,
        has_paths: $has_paths:ident,
        attrs: [$($attrs:tt)*],
        rest: [tags: [$(($tag_name:expr, $tag_desc:expr $(,)?)),* $(,)?] $(, $($rest:tt)*)?]
    ) => {
        $crate::lrs_doc!(@parse
            meta: [$($meta)*],
            vis: [$($vis)*],
            name: $name,
            has_paths: $has_paths,
            attrs: [$($attrs)* #[openapi(tags($((name = $tag_name, description = $tag_desc)),*))]],
            rest: [$($($rest)*)?]
        );
    };

    (@parse
        meta: [$($meta:tt)*],
        vis: [$($vis:tt)*],
        name: $name:ident,
        has_paths: true,
        attrs: [$($attrs:tt)*],
        rest: []
    ) => {
        $($meta)*
        #[derive(::core::fmt::Debug, $crate::utoipa::OpenApi)]
        $($attrs)*
        $($vis)* struct $name;
    };

    (@parse
        meta: [$($meta:tt)*],
        vis: [$($vis:tt)*],
        name: $name:ident,
        has_paths: false,
        attrs: [$($attrs:tt)*],
        rest: []
    ) => {
        ::core::compile_error!("`lrs_doc!` requires a `paths: [...]` section");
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
