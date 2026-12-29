# laravel-rust-swagger

[![Crates.io](https://img.shields.io/crates/v/laravel-rust-swagger.svg)](https://crates.io/crates/laravel-rust-swagger)
[![Documentation](https://docs.rs/laravel-rust-swagger/badge.svg)](https://docs.rs/laravel-rust-swagger)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Lightweight, L5-Swagger-inspired, code-first OpenAPI and Swagger UI integration for [`laravel-rust`](https://crates.io/crates/laravel-rust) `0.7`, built on [`utoipa`](https://crates.io/crates/utoipa) `6.0`.

## Features

- **Single-dependency setup** — re-exports `utoipa` (with `macros` enabled), the `lrs_doc!` macro, a short `LRS` alias (`#[LRS::path(...)]`), and a convenient `prelude`, so apps only need `laravel-rust-swagger` in `Cargo.toml`.
- **Code-first OpenAPI via `utoipa`** — serve any `utoipa::openapi::OpenApi` spec directly from your Rust handlers and schemas.
- **L5-Swagger-style environment config** — configure routes, title/version overrides, and enable/disable toggle via `SWAGGER_*` variables.
- **Enabled out of the box** — Swagger UI is enabled by default regardless of `APP_ENV`, and can be disabled in production with `SWAGGER_ENABLED=false` (returning `404`).
- **Two ways to mount** — register via `SwaggerServiceProvider` in `src/app.rs`, or attach directly to any `Router` (including middleware groups) with `register_routes` / `SwaggerRouterExt`.
- **Minimal footprint** — depends on `laravel-rust` with `default-features = false` so it never forces Inertia or MiniJinja onto your app.

## Installation

Add `laravel-rust-swagger` to your `Cargo.toml` — no separate `utoipa` dependency is required:

```toml
[dependencies]
laravel-rust = "0.7"
laravel-rust-swagger = "0.1"
```

## Quickstart

### Option 1: Service Provider (`src/app.rs`)

Import `laravel_rust_swagger::prelude::*`, annotate handlers with `#[LRS::path(...)]` and schemas with `#[derive(ToSchema)]`, declare your OpenAPI doc with `lrs_doc!`, and register `SwaggerServiceProvider`:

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

> `lrs_doc!` also supports optional visibility (`pub ApiDoc`) and omitting `schemas: [...]`. If you need advanced OpenAPI attributes (such as `servers`, `security`, `tags`, or inline `info(...)`), `#[derive(OpenApi)]` and `#[openapi(...)]` continue to work directly as well.
>
> `LRS` is a short alias for the re-exported `utoipa` crate. `laravel_rust_swagger::prelude::*` keeps `utoipa` in scope so macro expansions compile without adding `utoipa` to `Cargo.toml` (and `#[utoipa::path(...)]` continues to work if you prefer it).

By default (unless `SWAGGER_ENABLED=false` is set):

- Swagger UI is served at `GET /api/documentation` (loads Swagger UI v5 CSS/JS assets from the `unpkg.com` CDN)
- OpenAPI JSON is served at `GET /api/documentation/openapi.json`

To disable Swagger UI in production, set `SWAGGER_ENABLED=false` in your environment.

Because `SwaggerServiceProvider` registers `SwaggerConfig` as a Laravel configuration section, you can also override individual settings in `src/app.rs`:

```rust
use laravel::Application;
use laravel_rust_swagger::{SwaggerConfig, SwaggerServiceProvider};

Application::configure()
    .with_providers(|providers| {
        providers.add(SwaggerServiceProvider::from_openapi::<ApiDoc>());
    })
    .with_config(|config, _| {
        config.section_mut::<SwaggerConfig>().title = Some("Orders API".to_owned());
    });
```

### Option 2: Direct Router Helper (`src/routes/`)

Mount Swagger routes directly on a `laravel::routing::Router`, optionally wrapped in middleware:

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

## Configuration

`SwaggerConfig::from_env()` (and `SwaggerServiceProvider`) reads the following environment variables:

| Variable | Default | Description |
| --- | --- | --- |
| `SWAGGER_ENABLED` | `true` | Enables or disables Swagger UI and OpenAPI JSON routes regardless of `APP_ENV`. Set `SWAGGER_ENABLED=false` (or `0`, `no`, `off`) to disable in production (`404`). |
| `SWAGGER_ROUTE` | `/api/documentation` | URI path for the Swagger UI HTML page (loads Swagger UI v5 assets from `unpkg.com` CDN). |
| `SWAGGER_JSON_ROUTE` | `/api/documentation/openapi.json` | URI path for the OpenAPI JSON specification. |
| `SWAGGER_TITLE` | *(none)* | Optional override for `info.title` and the HTML `<title>`. |
| `SWAGGER_VERSION` | *(none)* | Optional override for `info.version`. |

> **Production note:** Swagger UI is enabled by default so local setups work with zero configuration. Set `SWAGGER_ENABLED=false` in production environments if you do not want documentation endpoints exposed publicly.

## License

Licensed under the [MIT License](LICENSE).
