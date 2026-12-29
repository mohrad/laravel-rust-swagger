# Changelog

## [0.3.0] - 2026-12-29

### Added

- First-class `security` section in `lrs_doc!` (`security = [...]` / `security: [...]`) supporting `bearer("name")` (with optional format such as `"JWT"`), `api_key("name", header: "..." | query: "..." | cookie: "...")`, and `basic("name")`, automatically emitted under `components.securitySchemes`.
- First-class route middleware support via `SwaggerServiceProvider::middleware(...)` and `SwaggerRouterExt::swagger_with_middleware(...)`, while keeping `route.middleware(...).group(|route| { route.swagger(...); })` unchanged.
- Added `## Supported Versions` table and `security` / middleware examples in `README.md`, and updated `parity.toml` with covered status and tests for `security-schemes` and `route-middleware`.

## [0.2.1] - 2026-12-29

### Fixed

- Bundled Swagger UI v5 static assets (`swagger-ui.css`, `swagger-ui-bundle.js`, `swagger-ui-standalone-preset.js`, `favicon-32x32.png`) directly into the crate binary with `include_bytes!` and served them locally under `<SWAGGER_ROUTE>/assets/{file}` with `Content-Type` and `Cache-Control` headers—Swagger UI now works completely offline with no `unpkg.com` CDN dependency.
- Updated `Cargo.toml` with an explicit `include` allowlist (`src/**/*`, `tests/**/*`, `assets/**/*`, `Cargo.toml`, `README.md`, `CHANGELOG.md`, `LICENSE`), `homepage`, and refined crates.io discovery metadata.

## [0.2.0] - 2026-12-29

### Added

- Extended `lrs_doc!` to optionally accept `info: (...)`, `servers: [(url, description), ...]`, and `tags: [(name, description), ...]` in any order while keeping `paths: [...]` required, `schemas: [...]` optional, and full backward compatibility with `0.1.0`.
- Added integration tests verifying `info`, `servers`, and `tags` output in the served OpenAPI JSON.
- Updated `README.md` and crate-level docs to document the expanded `lrs_doc!` options under Advanced Usage.

## [0.1.0] - 2026-12-29

### Added

- Single-dependency `utoipa` `6.0` re-export (`laravel_rust_swagger::utoipa`), short `LRS` alias (`#[LRS::path(...)]`), and `prelude` module (`lrs_doc`, `LRS`, `utoipa`, `OpenApi`, `ToSchema`, `path`, etc.)—no separate `utoipa` entry needed in `Cargo.toml`.
- `lrs_doc!` declarative macro for defining `OpenApi` document structs cleanly with `paths: [...]` and optional `schemas: [...]` (with full `#[derive(OpenApi)]` still supported for advanced attributes like `servers` and `security`).
- `SwaggerServiceProvider`, `register_routes`, and `SwaggerRouterExt::swagger` for mounting Swagger UI (via `unpkg.com` CDN) and OpenAPI JSON routes in `laravel-rust` `0.7` applications.
- `SwaggerConfig` (`from_env()`, `from_laravel_env(&Env)`, and fluent builders) reading `SWAGGER_ENABLED` (default `true`; set `SWAGGER_ENABLED=false` in production to return `404`), `SWAGGER_ROUTE`, `SWAGGER_JSON_ROUTE`, `SWAGGER_TITLE`, and `SWAGGER_VERSION`.
- `SwaggerDocument` and `render_swagger_ui` for serving the OpenAPI JSON spec and HTML-escaped Swagger UI page.
