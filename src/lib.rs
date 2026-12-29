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
//! [`lrs_doc!`] for optional `info`, `servers`, `tags`, and `security`
//! configuration (`#[derive(OpenApi)]` also remains available for any unmapped
//! attribute).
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
/// Works seamlessly with `use laravel_rust_swagger::prelude::*;`. Supports
/// optional visibility (such as `pub`), optional doc comments/attributes,
/// required `paths: [...]`, and optional `schemas: [...]`, `info: (...)`,
/// `servers: [...]`, `tags: [...]`, and `security: [...]` (or `security = [...]`)
/// in any order (with optional trailing commas).
///
/// For any unmapped OpenAPI attribute, `#[derive(OpenApi)]` remains available
/// directly.
///
/// # Supported sections
///
/// - `paths: [handler_a, module::handler_b]` *(required)*
/// - `schemas: [TypeA, TypeB]` *(optional)*
/// - `info: (title = "...", version = "...", description = "...")` *(optional; all fields optional)*
/// - `servers: [("http://localhost:8000", "Local"), ...]` *(optional)*
/// - `tags: [("Demo", "Demo endpoints"), ...]` *(optional)*
/// - `security: [...]` or `security = [...]` *(optional)* — supports:
///   - `bearer("bearer_auth")` or `bearer("bearer_auth", "JWT")` (or `bearer("bearer_auth", format: "JWT")`)
///   - `api_key("api_key", header: "X-API-Key")` (also `query: "..."` and `cookie: "..."`)
///   - `basic("basic_auth")`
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
/// With `info`, `servers`, `tags`, and `security`:
///
/// ```no_run
/// use laravel_rust_swagger::prelude::*;
///
/// #[LRS::path(
///     get,
///     path = "/api/health",
///     tag = "System",
///     security(("bearer_auth" = [])),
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
///     security: [
///         bearer("bearer_auth", "JWT"),
///         api_key("api_key", header: "X-API-Key"),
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
            security: [],
            rest: [$($rest)*]
        );
    };

    (@parse
        meta: [$($meta:tt)*],
        vis: [$($vis:tt)*],
        name: $name:ident,
        has_paths: $has_paths:ident,
        attrs: [$($attrs:tt)*],
        security: [$($security:tt)*],
        rest: [paths: [$($path:path),* $(,)?] $(, $($rest:tt)*)?]
    ) => {
        $crate::lrs_doc!(@parse
            meta: [$($meta)*],
            vis: [$($vis)*],
            name: $name,
            has_paths: true,
            attrs: [$($attrs)* #[openapi(paths($($path),*))]],
            security: [$($security)*],
            rest: [$($($rest)*)?]
        );
    };

    (@parse
        meta: [$($meta:tt)*],
        vis: [$($vis:tt)*],
        name: $name:ident,
        has_paths: $has_paths:ident,
        attrs: [$($attrs:tt)*],
        security: [$($security:tt)*],
        rest: [schemas: [$($schema:ty),* $(,)?] $(, $($rest:tt)*)?]
    ) => {
        $crate::lrs_doc!(@parse
            meta: [$($meta)*],
            vis: [$($vis)*],
            name: $name,
            has_paths: $has_paths,
            attrs: [$($attrs)* #[openapi(components(schemas($($schema),*)))]],
            security: [$($security)*],
            rest: [$($($rest)*)?]
        );
    };

    (@parse
        meta: [$($meta:tt)*],
        vis: [$($vis:tt)*],
        name: $name:ident,
        has_paths: $has_paths:ident,
        attrs: [$($attrs:tt)*],
        security: [$($security:tt)*],
        rest: [info: ($($info:tt)*) $(, $($rest:tt)*)?]
    ) => {
        $crate::lrs_doc!(@parse
            meta: [$($meta)*],
            vis: [$($vis)*],
            name: $name,
            has_paths: $has_paths,
            attrs: [$($attrs)* #[openapi(info($($info)*))]],
            security: [$($security)*],
            rest: [$($($rest)*)?]
        );
    };

    (@parse
        meta: [$($meta:tt)*],
        vis: [$($vis:tt)*],
        name: $name:ident,
        has_paths: $has_paths:ident,
        attrs: [$($attrs:tt)*],
        security: [$($security:tt)*],
        rest: [servers: [$(($url:expr, $desc:literal $(,)?)),* $(,)?] $(, $($rest:tt)*)?]
    ) => {
        $crate::lrs_doc!(@parse
            meta: [$($meta)*],
            vis: [$($vis)*],
            name: $name,
            has_paths: $has_paths,
            attrs: [$($attrs)* #[openapi(servers($((url = $url, description = $desc)),*))]],
            security: [$($security)*],
            rest: [$($($rest)*)?]
        );
    };

    (@parse
        meta: [$($meta:tt)*],
        vis: [$($vis:tt)*],
        name: $name:ident,
        has_paths: $has_paths:ident,
        attrs: [$($attrs:tt)*],
        security: [$($security:tt)*],
        rest: [tags: [$(($tag_name:expr, $tag_desc:expr $(,)?)),* $(,)?] $(, $($rest:tt)*)?]
    ) => {
        $crate::lrs_doc!(@parse
            meta: [$($meta)*],
            vis: [$($vis)*],
            name: $name,
            has_paths: $has_paths,
            attrs: [$($attrs)* #[openapi(tags($((name = $tag_name, description = $tag_desc)),*))]],
            security: [$($security)*],
            rest: [$($($rest)*)?]
        );
    };

    (@parse
        meta: [$($meta:tt)*],
        vis: [$($vis:tt)*],
        name: $name:ident,
        has_paths: $has_paths:ident,
        attrs: [$($attrs:tt)*],
        security: [$($security:tt)*],
        rest: [security: [$($schemes:tt)*] $(, $($rest:tt)*)?]
    ) => {
        $crate::lrs_doc!(@parse_security
            meta: [$($meta)*],
            vis: [$($vis)*],
            name: $name,
            has_paths: $has_paths,
            attrs: [$($attrs)*],
            security: [$($security)*],
            schemes: [$($schemes)*],
            rest: [$($($rest)*)?]
        );
    };

    (@parse
        meta: [$($meta:tt)*],
        vis: [$($vis:tt)*],
        name: $name:ident,
        has_paths: $has_paths:ident,
        attrs: [$($attrs:tt)*],
        security: [$($security:tt)*],
        rest: [security = [$($schemes:tt)*] $(, $($rest:tt)*)?]
    ) => {
        $crate::lrs_doc!(@parse_security
            meta: [$($meta)*],
            vis: [$($vis)*],
            name: $name,
            has_paths: $has_paths,
            attrs: [$($attrs)*],
            security: [$($security)*],
            schemes: [$($schemes)*],
            rest: [$($($rest)*)?]
        );
    };

    (@parse_security
        meta: [$($meta:tt)*],
        vis: [$($vis:tt)*],
        name: $name:ident,
        has_paths: $has_paths:ident,
        attrs: [$($attrs:tt)*],
        security: [$($security:tt)*],
        schemes: [],
        rest: [$($rest:tt)*]
    ) => {
        $crate::lrs_doc!(@parse
            meta: [$($meta)*],
            vis: [$($vis)*],
            name: $name,
            has_paths: $has_paths,
            attrs: [$($attrs)*],
            security: [$($security)*],
            rest: [$($rest)*]
        );
    };

    (@parse_security
        meta: [$($meta:tt)*],
        vis: [$($vis:tt)*],
        name: $name:ident,
        has_paths: $has_paths:ident,
        attrs: [$($attrs:tt)*],
        security: [$($security:tt)*],
        schemes: [bearer($scheme_name:expr $(,)?) $(, $($more:tt)*)?],
        rest: [$($rest:tt)*]
    ) => {
        $crate::lrs_doc!(@parse_security
            meta: [$($meta)*],
            vis: [$($vis)*],
            name: $name,
            has_paths: $has_paths,
            attrs: [$($attrs)*],
            security: [$($security)* (bearer, $scheme_name, ::core::option::Option::None)],
            schemes: [$($($more)*)?],
            rest: [$($rest)*]
        );
    };

    (@parse_security
        meta: [$($meta:tt)*],
        vis: [$($vis:tt)*],
        name: $name:ident,
        has_paths: $has_paths:ident,
        attrs: [$($attrs:tt)*],
        security: [$($security:tt)*],
        schemes: [bearer($scheme_name:expr, $format:expr $(,)?) $(, $($more:tt)*)?],
        rest: [$($rest:tt)*]
    ) => {
        $crate::lrs_doc!(@parse_security
            meta: [$($meta)*],
            vis: [$($vis)*],
            name: $name,
            has_paths: $has_paths,
            attrs: [$($attrs)*],
            security: [$($security)* (bearer, $scheme_name, ::core::option::Option::Some($format))],
            schemes: [$($($more)*)?],
            rest: [$($rest)*]
        );
    };

    (@parse_security
        meta: [$($meta:tt)*],
        vis: [$($vis:tt)*],
        name: $name:ident,
        has_paths: $has_paths:ident,
        attrs: [$($attrs:tt)*],
        security: [$($security:tt)*],
        schemes: [bearer($scheme_name:expr, format: $format:expr $(,)?) $(, $($more:tt)*)?],
        rest: [$($rest:tt)*]
    ) => {
        $crate::lrs_doc!(@parse_security
            meta: [$($meta)*],
            vis: [$($vis)*],
            name: $name,
            has_paths: $has_paths,
            attrs: [$($attrs)*],
            security: [$($security)* (bearer, $scheme_name, ::core::option::Option::Some($format))],
            schemes: [$($($more)*)?],
            rest: [$($rest)*]
        );
    };

    (@parse_security
        meta: [$($meta:tt)*],
        vis: [$($vis:tt)*],
        name: $name:ident,
        has_paths: $has_paths:ident,
        attrs: [$($attrs:tt)*],
        security: [$($security:tt)*],
        schemes: [basic($scheme_name:expr $(,)?) $(, $($more:tt)*)?],
        rest: [$($rest:tt)*]
    ) => {
        $crate::lrs_doc!(@parse_security
            meta: [$($meta)*],
            vis: [$($vis)*],
            name: $name,
            has_paths: $has_paths,
            attrs: [$($attrs)*],
            security: [$($security)* (basic, $scheme_name)],
            schemes: [$($($more)*)?],
            rest: [$($rest)*]
        );
    };

    (@parse_security
        meta: [$($meta:tt)*],
        vis: [$($vis:tt)*],
        name: $name:ident,
        has_paths: $has_paths:ident,
        attrs: [$($attrs:tt)*],
        security: [$($security:tt)*],
        schemes: [api_key($scheme_name:expr, header: $param_name:expr $(,)?) $(, $($more:tt)*)?],
        rest: [$($rest:tt)*]
    ) => {
        $crate::lrs_doc!(@parse_security
            meta: [$($meta)*],
            vis: [$($vis)*],
            name: $name,
            has_paths: $has_paths,
            attrs: [$($attrs)*],
            security: [$($security)* (api_key_header, $scheme_name, $param_name)],
            schemes: [$($($more)*)?],
            rest: [$($rest)*]
        );
    };

    (@parse_security
        meta: [$($meta:tt)*],
        vis: [$($vis:tt)*],
        name: $name:ident,
        has_paths: $has_paths:ident,
        attrs: [$($attrs:tt)*],
        security: [$($security:tt)*],
        schemes: [api_key($scheme_name:expr, query: $param_name:expr $(,)?) $(, $($more:tt)*)?],
        rest: [$($rest:tt)*]
    ) => {
        $crate::lrs_doc!(@parse_security
            meta: [$($meta)*],
            vis: [$($vis)*],
            name: $name,
            has_paths: $has_paths,
            attrs: [$($attrs)*],
            security: [$($security)* (api_key_query, $scheme_name, $param_name)],
            schemes: [$($($more)*)?],
            rest: [$($rest)*]
        );
    };

    (@parse_security
        meta: [$($meta:tt)*],
        vis: [$($vis:tt)*],
        name: $name:ident,
        has_paths: $has_paths:ident,
        attrs: [$($attrs:tt)*],
        security: [$($security:tt)*],
        schemes: [api_key($scheme_name:expr, cookie: $param_name:expr $(,)?) $(, $($more:tt)*)?],
        rest: [$($rest:tt)*]
    ) => {
        $crate::lrs_doc!(@parse_security
            meta: [$($meta)*],
            vis: [$($vis)*],
            name: $name,
            has_paths: $has_paths,
            attrs: [$($attrs)*],
            security: [$($security)* (api_key_cookie, $scheme_name, $param_name)],
            schemes: [$($($more)*)?],
            rest: [$($rest)*]
        );
    };

    (@apply_security $openapi:ident, (bearer, $scheme_name:expr, $format:expr)) => {
        $crate::__private::add_bearer_security(&mut $openapi, $scheme_name, $format);
    };

    (@apply_security $openapi:ident, (basic, $scheme_name:expr)) => {
        $crate::__private::add_basic_security(&mut $openapi, $scheme_name);
    };

    (@apply_security $openapi:ident, (api_key_header, $scheme_name:expr, $param_name:expr)) => {
        $crate::__private::add_api_key_header(&mut $openapi, $scheme_name, $param_name);
    };

    (@apply_security $openapi:ident, (api_key_query, $scheme_name:expr, $param_name:expr)) => {
        $crate::__private::add_api_key_query(&mut $openapi, $scheme_name, $param_name);
    };

    (@apply_security $openapi:ident, (api_key_cookie, $scheme_name:expr, $param_name:expr)) => {
        $crate::__private::add_api_key_cookie(&mut $openapi, $scheme_name, $param_name);
    };

    (@parse
        meta: [$($meta:tt)*],
        vis: [$($vis:tt)*],
        name: $name:ident,
        has_paths: true,
        attrs: [$($attrs:tt)*],
        security: [],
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
        has_paths: true,
        attrs: [$($attrs:tt)*],
        security: [$($sec:tt)+],
        rest: []
    ) => {
        $($meta)*
        #[derive(::core::fmt::Debug)]
        $($vis)* struct $name;

        const _: () = {
            #[derive($crate::utoipa::OpenApi)]
            $($attrs)*
            struct __LrsDocInner;

            impl $crate::utoipa::OpenApi for $name {
                fn openapi() -> $crate::utoipa::openapi::OpenApi {
                    let mut openapi = <__LrsDocInner as $crate::utoipa::OpenApi>::openapi();
                    $(
                        $crate::lrs_doc!(@apply_security openapi, $sec);
                    )+
                    openapi
                }
            }
        };
    };

    (@parse
        meta: [$($meta:tt)*],
        vis: [$($vis:tt)*],
        name: $name:ident,
        has_paths: false,
        attrs: [$($attrs:tt)*],
        security: [$($security:tt)*],
        rest: []
    ) => {
        ::core::compile_error!("`lrs_doc!` requires a `paths: [...]` section");
    };
}

#[doc(hidden)]
pub mod __private {
    use utoipa::openapi::security::{
        ApiKey, ApiKeyValue, Http, HttpAuthScheme, HttpBuilder, SecurityScheme,
    };
    use utoipa::openapi::{Components, OpenApi};

    pub fn add_bearer_security(openapi: &mut OpenApi, name: &str, bearer_format: Option<&str>) {
        let mut builder = HttpBuilder::new().scheme(HttpAuthScheme::Bearer);
        if let Some(format) = bearer_format {
            builder = builder.bearer_format(format);
        }

        openapi
            .components
            .get_or_insert_with(Components::new)
            .add_security_scheme(name, SecurityScheme::Http(builder.build()));
    }

    pub fn add_basic_security(openapi: &mut OpenApi, name: &str) {
        openapi
            .components
            .get_or_insert_with(Components::new)
            .add_security_scheme(name, SecurityScheme::Http(Http::new(HttpAuthScheme::Basic)));
    }

    pub fn add_api_key_header(openapi: &mut OpenApi, name: &str, header_name: &str) {
        openapi
            .components
            .get_or_insert_with(Components::new)
            .add_security_scheme(
                name,
                SecurityScheme::ApiKey(ApiKey::Header(ApiKeyValue::new(header_name))),
            );
    }

    pub fn add_api_key_query(openapi: &mut OpenApi, name: &str, query_name: &str) {
        openapi
            .components
            .get_or_insert_with(Components::new)
            .add_security_scheme(
                name,
                SecurityScheme::ApiKey(ApiKey::Query(ApiKeyValue::new(query_name))),
            );
    }

    pub fn add_api_key_cookie(openapi: &mut OpenApi, name: &str, cookie_name: &str) {
        openapi
            .components
            .get_or_insert_with(Components::new)
            .add_security_scheme(
                name,
                SecurityScheme::ApiKey(ApiKey::Cookie(ApiKeyValue::new(cookie_name))),
            );
    }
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
