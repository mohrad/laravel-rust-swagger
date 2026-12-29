use laravel::http::{IntoResponse, Response, header};

const SWAGGER_UI_CSS: &[u8] = include_bytes!("../assets/swagger-ui/swagger-ui.css");
const SWAGGER_UI_BUNDLE_JS: &[u8] = include_bytes!("../assets/swagger-ui/swagger-ui-bundle.js");
const SWAGGER_UI_PRESET_JS: &[u8] =
    include_bytes!("../assets/swagger-ui/swagger-ui-standalone-preset.js");
const FAVICON_PNG: &[u8] = include_bytes!("../assets/swagger-ui/favicon-32x32.png");

const CACHE_CONTROL: &str = "public, max-age=86400";

pub(crate) struct Asset {
    pub(crate) bytes: &'static [u8],
    pub(crate) content_type: &'static str,
}

pub(crate) fn get(file: &str) -> Option<Asset> {
    match file {
        "swagger-ui.css" => Some(Asset {
            bytes: SWAGGER_UI_CSS,
            content_type: "text/css; charset=utf-8",
        }),
        "swagger-ui-bundle.js" => Some(Asset {
            bytes: SWAGGER_UI_BUNDLE_JS,
            content_type: "application/javascript; charset=utf-8",
        }),
        "swagger-ui-standalone-preset.js" => Some(Asset {
            bytes: SWAGGER_UI_PRESET_JS,
            content_type: "application/javascript; charset=utf-8",
        }),
        "favicon-32x32.png" => Some(Asset {
            bytes: FAVICON_PNG,
            content_type: "image/png",
        }),
        _ => None,
    }
}

pub(crate) fn asset_response(file: &str) -> Response {
    match get(file) {
        Some(asset) => asset.bytes.with_headers([
            (header::CONTENT_TYPE, asset.content_type),
            (header::CACHE_CONTROL, CACHE_CONTROL),
        ]),
        None => laravel::abort(404).into_response(),
    }
}

pub(crate) fn assets_base_route(ui_route: &str) -> String {
    let trimmed = ui_route.trim_end_matches('/');
    if trimmed.is_empty() {
        "/assets".to_owned()
    } else {
        format!("{trimmed}/assets")
    }
}

pub(crate) fn assets_route_pattern(ui_route: &str) -> String {
    format!("{}/{{file}}", assets_base_route(ui_route))
}
