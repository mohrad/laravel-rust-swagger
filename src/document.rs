use std::fmt;

use laravel::http::{IntoResponse, Response, header};
use laravel::view::Html;
use utoipa::openapi::OpenApi;

use crate::assets::assets_base_route;
use crate::config::{DEFAULT_ROUTE, SwaggerConfig};

const DEFAULT_PAGE_TITLE: &str = "API Documentation";

/// Prepared OpenAPI document and rendered Swagger UI HTML ready to be served.
///
/// Registered in the Laravel service container by [`crate::SwaggerServiceProvider`]
/// when Swagger is enabled.
#[derive(Clone)]
pub struct SwaggerDocument {
    openapi: OpenApi,
    spec_json: Result<String, String>,
    ui_html: String,
}

impl SwaggerDocument {
    /// Builds a prepared [`SwaggerDocument`] from an [`OpenApi`] specification and
    /// [`SwaggerConfig`], applying any configured title or version overrides.
    #[must_use]
    pub fn new(mut openapi: OpenApi, config: &SwaggerConfig) -> Self {
        if let Some(title) = config
            .title
            .as_deref()
            .map(str::trim)
            .filter(|text| !text.is_empty())
        {
            title.clone_into(&mut openapi.info.title);
        }

        if let Some(version) = config
            .version
            .as_deref()
            .map(str::trim)
            .filter(|text| !text.is_empty())
        {
            version.clone_into(&mut openapi.info.version);
        }

        let spec_json = openapi.to_json().map_err(|error| error.to_string());
        let ui_route = config.normalized_route();
        let json_route = config.normalized_json_route();
        let assets_route = assets_base_route(&ui_route);
        let ui_html =
            render_swagger_ui_with_assets(&openapi.info.title, &json_route, &assets_route);

        Self {
            openapi,
            spec_json,
            ui_html,
        }
    }

    /// Returns the OpenAPI specification with any configured overrides applied.
    #[must_use]
    pub fn openapi(&self) -> &OpenApi {
        &self.openapi
    }

    /// Returns the rendered Swagger UI HTML document.
    #[must_use]
    pub fn html(&self) -> &str {
        &self.ui_html
    }

    /// Returns the serialized OpenAPI JSON document.
    ///
    /// # Errors
    ///
    /// Returns a `500` error if the OpenAPI document failed to serialize to JSON.
    pub fn spec_json(&self) -> laravel::Result<&str> {
        self.spec_json.as_deref().map_err(|error| {
            laravel::abort_with(500, format!("Failed to serialize OpenAPI spec: {error}"))
        })
    }

    pub(crate) fn ui_response(&self) -> Html {
        Html::raw(self.ui_html.clone())
    }

    pub(crate) fn json_response(&self) -> Response {
        match self.spec_json() {
            Ok(json) => json
                .to_owned()
                .with_header(header::CONTENT_TYPE, "application/json"),
            Err(error) => error.into_response(),
        }
    }
}

impl fmt::Debug for SwaggerDocument {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SwaggerDocument")
            .field("title", &self.openapi.info.title)
            .field("version", &self.openapi.info.version)
            .field("paths", &self.openapi.paths.paths.len())
            .finish_non_exhaustive()
    }
}

/// Renders a self-hosted Swagger UI HTML page pointing to `json_route` and
/// loading bundled Swagger UI assets from the default `/api/documentation/assets`
/// prefix (no external CDN).
///
/// The page title is HTML-escaped and `json_route` is encoded safely for an
/// inline JavaScript string literal.
#[must_use]
pub fn render_swagger_ui(title: &str, json_route: &str) -> String {
    render_swagger_ui_with_assets(title, json_route, &assets_base_route(DEFAULT_ROUTE))
}

/// Renders a self-hosted Swagger UI HTML page pointing to `json_route` and
/// loading bundled Swagger UI assets from `assets_route` (no external CDN).
///
/// The page title and `assets_route` are HTML-escaped, and `json_route` is
/// encoded safely for an inline JavaScript string literal.
#[must_use]
pub fn render_swagger_ui_with_assets(title: &str, json_route: &str, assets_route: &str) -> String {
    let page_title = if title.trim().is_empty() {
        DEFAULT_PAGE_TITLE
    } else {
        title.trim()
    };
    let escaped_title = escape_html(page_title);
    let escaped_assets = escape_html(assets_route.trim_end_matches('/'));
    let encoded_url = encode_js_string(json_route);

    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <title>{escaped_title}</title>
    <link rel="icon" type="image/png" href="{escaped_assets}/favicon-32x32.png" sizes="32x32">
    <link rel="stylesheet" href="{escaped_assets}/swagger-ui.css">
    <style>
        html {{ box-sizing: border-box; overflow-y: scroll; }}
        *, *::before, *::after {{ box-sizing: inherit; }}
        body {{ margin: 0; background: #fafafa; }}
    </style>
</head>
<body>
    <div id="swagger-ui"></div>
    <script src="{escaped_assets}/swagger-ui-bundle.js"></script>
    <script src="{escaped_assets}/swagger-ui-standalone-preset.js"></script>
    <script>
        window.onload = function () {{
            window.ui = SwaggerUIBundle({{
                url: {encoded_url},
                dom_id: '#swagger-ui',
                deepLinking: true,
                presets: [
                    SwaggerUIBundle.presets.apis,
                    SwaggerUIStandalonePreset
                ],
                layout: "StandaloneLayout"
            }});
        }};
    </script>
</body>
</html>
"#
    )
}

fn escape_html(input: &str) -> String {
    let mut escaped = String::with_capacity(input.len());

    for ch in input.chars() {
        match ch {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#x27;"),
            _ => escaped.push(ch),
        }
    }

    escaped
}

fn encode_js_string(input: &str) -> String {
    let mut encoded = String::with_capacity(input.len() + 2);
    encoded.push('"');

    for ch in input.chars() {
        match ch {
            '\\' => encoded.push_str("\\\\"),
            '"' => encoded.push_str("\\\""),
            '\'' => encoded.push_str("\\u0027"),
            '\n' => encoded.push_str("\\n"),
            '\r' => encoded.push_str("\\r"),
            '<' => encoded.push_str("\\u003C"),
            '>' => encoded.push_str("\\u003E"),
            '&' => encoded.push_str("\\u0026"),
            '\u{2028}' => encoded.push_str("\\u2028"),
            '\u{2029}' => encoded.push_str("\\u2029"),
            _ => encoded.push(ch),
        }
    }

    encoded.push('"');
    encoded
}

#[cfg(test)]
mod tests {
    use utoipa::openapi::{Info, OpenApi, Paths};

    use super::*;

    #[test]
    fn renders_swagger_ui_html_with_local_assets_and_no_cdn() {
        let html = render_swagger_ui(
            r#"Orders & "Billing" <API>"#,
            "/api/docs/openapi.json?x=</script>",
        );

        assert!(html.contains("<!DOCTYPE html>"));
        assert!(html.contains("<title>Orders &amp; &quot;Billing&quot; &lt;API&gt;</title>"));
        assert!(html.contains(r#"<div id="swagger-ui"></div>"#));
        assert!(html.contains(r#"href="/api/documentation/assets/swagger-ui.css""#));
        assert!(html.contains(r#"href="/api/documentation/assets/favicon-32x32.png""#));
        assert!(html.contains(r#"src="/api/documentation/assets/swagger-ui-bundle.js""#));
        assert!(
            html.contains(r#"src="/api/documentation/assets/swagger-ui-standalone-preset.js""#)
        );
        assert!(html.contains(r#"url: "/api/docs/openapi.json?x=\u003C/script\u003E""#));
        assert!(html.contains("SwaggerUIBundle"));
        assert!(!html.contains("unpkg.com"));
        assert!(!html.contains("jsdelivr"));
        assert!(!html.contains("https://"));
        assert!(!html.contains("http://"));
    }

    #[test]
    fn document_uses_custom_route_prefix_for_local_assets() {
        let openapi = OpenApi::new(Info::new("Custom API", "1.0.0"), Paths::new());
        let config = SwaggerConfig::default()
            .with_route("/docs")
            .with_json_route("/docs/openapi.json");

        let document = SwaggerDocument::new(openapi, &config);

        assert!(
            document
                .html()
                .contains(r#"href="/docs/assets/swagger-ui.css""#)
        );
        assert!(
            document
                .html()
                .contains(r#"src="/docs/assets/swagger-ui-bundle.js""#)
        );
        assert!(!document.html().contains("unpkg.com"));
    }

    #[test]
    fn blank_title_falls_back_to_default_page_title() {
        let html = render_swagger_ui("   ", "/api/documentation/openapi.json");

        assert!(html.contains("<title>API Documentation</title>"));
    }

    #[test]
    fn document_applies_title_and_version_overrides() {
        let openapi = OpenApi::new(Info::new("Original API", "0.1.0"), Paths::new());
        let config = SwaggerConfig::default()
            .with_enabled(true)
            .with_json_route("/docs/spec.json")
            .with_title("Overridden API")
            .with_version("2.0.0");

        let document = SwaggerDocument::new(openapi, &config);

        assert_eq!(document.openapi().info.title, "Overridden API");
        assert_eq!(document.openapi().info.version, "2.0.0");
        assert!(document.html().contains("<title>Overridden API</title>"));
        assert!(document.html().contains(r#"url: "/docs/spec.json""#));

        let json = document.spec_json().expect("OpenAPI spec should serialize");
        assert!(json.contains(r#""title":"Overridden API""#));
        assert!(json.contains(r#""version":"2.0.0""#));
    }

    #[test]
    fn document_preserves_original_metadata_when_overrides_unset() {
        let openapi = OpenApi::new(Info::new("Pet Store", "1.2.3"), Paths::new());
        let config = SwaggerConfig::default().with_enabled(true);

        let document = SwaggerDocument::new(openapi, &config);

        assert_eq!(document.openapi().info.title, "Pet Store");
        assert_eq!(document.openapi().info.version, "1.2.3");
        assert!(document.html().contains("<title>Pet Store</title>"));
    }
}
