//! Route handlers used by [`crate::SwaggerServiceProvider`].
//!
//! Because `laravel-rust` identifies routes by their handler functions, applications
//! can link to the registered Swagger UI or OpenAPI JSON endpoints with `route!`:
//!
//! ```no_run
//! use laravel::prelude::*;
//! use laravel_rust_swagger::handlers;
//!
//! fn example() -> laravel::Result<String> {
//!     route!(handlers::ui)
//! }
//! ```

use laravel::container::Inject;
use laravel::http::Response;
use laravel::routing::Params;
use laravel::view::Html;

use crate::assets;
use crate::document::SwaggerDocument;

/// Serves the Swagger UI HTML page.
pub async fn ui(document: Inject<SwaggerDocument>) -> Html {
    document.ui_response()
}

/// Serves the OpenAPI JSON specification.
pub async fn openapi_json(document: Inject<SwaggerDocument>) -> Response {
    document.json_response()
}

/// Serves an embedded Swagger UI static asset by filename.
pub async fn asset(Params(file): Params<String>) -> Response {
    assets::asset_response(&file)
}
