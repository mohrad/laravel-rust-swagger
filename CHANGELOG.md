# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-12-29

### Added

- `SwaggerConfig` with `from_env()`, `from_laravel_env(&Env)`, and fluent builder methods supporting `SWAGGER_ENABLED`, `SWAGGER_ROUTE`, `SWAGGER_JSON_ROUTE`, `SWAGGER_TITLE`, and `SWAGGER_VERSION`.
- `SwaggerServiceProvider` for registering Swagger configuration, document state, and routes in `laravel-rust` `0.7` applications.
- `register_routes` and `SwaggerRouterExt::swagger` helpers for direct registration on `laravel::routing::Router` (including inside middleware groups).
- `SwaggerDocument` and `render_swagger_ui` for serving the OpenAPI JSON spec (`utoipa::openapi::OpenApi`) and Swagger UI HTML page.
- `lrs_doc!` declarative macro for defining `OpenApi` document structs cleanly with `paths: [...]` and optional `schemas: [...]`.
- `utoipa` re-export (`laravel_rust_swagger::utoipa`), short `LRS` alias (`#[LRS::path(...)]`), and `prelude` module (`lrs_doc`, `LRS`, `utoipa`, `OpenApi`, `ToSchema`, `path`, etc.) for single-dependency usage without adding `utoipa` to `Cargo.toml`.
- Enabled by default regardless of `APP_ENV`; setting `SWAGGER_ENABLED=false` (or `0`, `no`, `off`) registers no routes (`404`).
