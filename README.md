# laravel-rust-swagger

[![Crates.io](https://img.shields.io/crates/v/laravel-rust-swagger.svg)](https://crates.io/crates/laravel-rust-swagger)
[![Documentation](https://docs.rs/laravel-rust-swagger/badge.svg)](https://docs.rs/laravel-rust-swagger)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Lightweight, L5-Swagger-inspired, code-first OpenAPI and Swagger UI integration for [`laravel-rust`](https://crates.io/crates/laravel-rust).

## Compatibility

- **`laravel-rust` `0.7`**
- **`utoipa` `6.0`** (bundled and re-exported internally — no need to add it to `Cargo.toml`)

## Features

- **Single-dependency setup** — exports `prelude::*`, `#[LRS::path(...)]`, `#[derive(ToSchema)]`, and `lrs_doc!` out of the box.
- **Self-hosted & offline-ready** — Swagger UI v5 static assets are embedded directly in the binary and served locally (no external CDN).
- **Code-first OpenAPI** — generates OpenAPI 3.1 JSON specs directly from your Rust handlers and schemas.
- **L5-Swagger-style configuration** — configure routes, title/version overrides, and toggling via `SWAGGER_*` environment variables.
- **Flexible mounting** — register via `SwaggerServiceProvider` or attach directly to any `Router` with middleware.
- **Minimal footprint** — depends on `laravel-rust` with `default-features = false` so it never pulls Inertia or MiniJinja into your app.

## Installation

Add `laravel-rust-swagger` to your application's `Cargo.toml`:

```toml
[dependencies]
laravel-rust = "0.7"
laravel-rust-swagger = "0.2"
```

## Quickstart

Import `laravel_rust_swagger::prelude::*`, annotate handlers with `#[LRS::path(...)]` and schemas with `#[derive(ToSchema)]`, declare your document with `lrs_doc!`, and register `SwaggerServiceProvider` in `src/app.rs`:

```rust
use laravel::Application;
use laravel_rust_swagger::prelude::*;

#[derive(ToSchema)]
struct Pet {
    id: u64,
    name: String,
}

#[LRS::path(
    get,
    path = "/api/pets",
    responses((status = 200, description = "List pets", body = [Pet]))
)]
async fn list_pets() {}

lrs_doc! {
    ApiDoc,
    paths: [list_pets],
    schemas: [Pet],
}

pub fn configure() -> laravel::foundation::ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(SwaggerServiceProvider::from_openapi::<ApiDoc>());
        })
}
```

Once registered, your documentation is served locally out of the box (offline-ready, no external CDN):

- `GET /api/documentation` — Swagger UI (bundled v5 assets served from `/api/documentation/assets/*`)
- `GET /api/documentation/openapi.json` — OpenAPI JSON specification

`lrs_doc!` also accepts optional visibility (`pub ApiDoc`) and lets you omit `schemas: [...]`.

## Configuration

`SwaggerConfig::from_env()` (and `SwaggerServiceProvider`) reads the following environment variables:

| Variable | Default | Description |
| --- | --- | --- |
| `SWAGGER_ENABLED` | `true` | Enables or disables route registration regardless of `APP_ENV`. Accepts `false`, `0`, `no`, or `off` to disable (`404`). |
| `SWAGGER_ROUTE` | `/api/documentation` | URI path serving the Swagger UI HTML page. |
| `SWAGGER_JSON_ROUTE` | `/api/documentation/openapi.json` | URI path serving the OpenAPI JSON specification. |
| `SWAGGER_TITLE` | *(none)* | Optional override for `info.title` and the HTML `<title>`. |
| `SWAGGER_VERSION` | *(none)* | Optional override for `info.version`. |

> **Production note:** Swagger UI is enabled by default so local development works with zero configuration. Set `SWAGGER_ENABLED=false` in production if you do not want documentation endpoints exposed publicly.

## Advanced Usage

### Overriding configuration in Rust

Because `SwaggerServiceProvider` registers `SwaggerConfig` as a Laravel config section, you can override individual fields in `src/app.rs`:

```rust
use laravel::Application;
use laravel_rust_swagger::prelude::*;

Application::configure()
    .with_providers(|providers| {
        providers.add(SwaggerServiceProvider::from_openapi::<ApiDoc>());
    })
    .with_config(|config, _| {
        config.section_mut::<SwaggerConfig>().title = Some("Orders API".to_owned());
    });
```

### Mounting on a `Router` with middleware

To protect Swagger routes with middleware (or mount them inside a specific route group), use `route.swagger(...)`:

```rust
use laravel::auth::Authenticate;
use laravel::prelude::*;
use laravel_rust_swagger::prelude::*;

pub fn routes(route: &mut Router) {
    let swagger = SwaggerConfig::from_env();

    route.middleware(Authenticate).group(|route| {
        route.swagger(ApiDoc::openapi(), &swagger);
    });
}
```

### Adding `info`, `servers`, and `tags` in `lrs_doc!`

`lrs_doc!` accepts optional `info`, `servers`, and `tags` sections (in any order) alongside `paths` and optional `schemas`:

```rust
use laravel_rust_swagger::prelude::*;

lrs_doc! {
    pub ApiDoc,
    info: (title = "My API", version = "1.0.0", description = "Public REST API"),
    paths: [list_pets],
    schemas: [Pet],
    servers: [
        ("http://localhost:8000", "Local"),
        ("https://api.example.com", "Production"),
    ],
    tags: [
        ("Pets", "Pet management endpoints"),
    ],
}
```

For any unmapped OpenAPI attribute (such as `security` or `modifiers`), `#[derive(OpenApi)]` remains available directly underneath.

## License

Licensed under the [MIT License](LICENSE).
