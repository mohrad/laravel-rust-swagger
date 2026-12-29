use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use laravel_rust_swagger::handlers;
use laravel_rust_swagger::prelude::*;

#[derive(ToSchema)]
#[allow(dead_code)]
struct Pet {
    id: u64,
    name: String,
}

#[LRS::path(
    get,
    path = "/api/pets",
    responses(
        (status = 200, description = "List pets", body = [Pet])
    )
)]
#[allow(dead_code)]
fn list_pets() {}

#[derive(OpenApi)]
#[openapi(
    paths(list_pets),
    components(schemas(Pet)),
    info(title = "Pet Store API", version = "1.0.0")
)]
struct ApiDoc;

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(SwaggerServiceProvider::from_openapi::<ApiDoc>());
        })
}

#[laravel::test]
async fn provider_serves_swagger_ui_and_openapi_json_by_default() {
    let app = configure().with_env("APP_ENV", "production").create();

    app.get(DEFAULT_ROUTE)
        .await
        .assert_ok()
        .assert_header_contains("content-type", "text/html")
        .assert_see_html("<title>Pet Store API</title>")
        .assert_see_html(r#"<div id="swagger-ui"></div>"#)
        .assert_see_html(r#"href="/api/documentation/assets/swagger-ui.css""#)
        .assert_see_html(r#"src="/api/documentation/assets/swagger-ui-bundle.js""#)
        .assert_see_html(r#"src="/api/documentation/assets/swagger-ui-standalone-preset.js""#)
        .assert_see_html(r#"url: "/api/documentation/openapi.json""#)
        .assert_dont_see("unpkg.com")
        .assert_dont_see("https://");

    app.get(DEFAULT_JSON_ROUTE)
        .await
        .assert_ok()
        .assert_header_contains("content-type", "application/json")
        .assert_json(json!({
            "info": {
                "title": "Pet Store API",
                "version": "1.0.0"
            },
            "paths": {
                "/api/pets": {
                    "get": {
                        "responses": {
                            "200": {
                                "description": "List pets"
                            }
                        }
                    }
                }
            }
        }));
}

#[laravel::test]
async fn provider_serves_all_embedded_swagger_ui_assets_locally() {
    let app = configure().create();

    let expected_assets = [
        ("swagger-ui.css", "text/css"),
        ("swagger-ui-bundle.js", "application/javascript"),
        ("swagger-ui-standalone-preset.js", "application/javascript"),
        ("favicon-32x32.png", "image/png"),
    ];

    for (file, content_type) in expected_assets {
        let response = app.get(format!("/api/documentation/assets/{file}")).await;

        response
            .assert_ok()
            .assert_header_contains("content-type", content_type)
            .assert_header_contains("cache-control", "max-age=");

        assert!(
            !response.bytes().is_empty(),
            "asset {file} should be non-empty"
        );
    }

    app.get("/api/documentation/assets/nonexistent.js")
        .await
        .assert_not_found();
}

#[laravel::test]
async fn provider_returns_not_found_when_explicitly_disabled() {
    for value in ["false", "0", "no", "off"] {
        let app = configure()
            .with_envs([("APP_ENV", "production"), ("SWAGGER_ENABLED", value)])
            .create();

        app.get(DEFAULT_ROUTE).await.assert_not_found();
        app.get(DEFAULT_JSON_ROUTE).await.assert_not_found();
        app.get("/api/documentation/assets/swagger-ui.css")
            .await
            .assert_not_found();
    }
}

#[laravel::test]
async fn provider_respects_custom_routes_and_metadata_overrides() {
    let app = configure()
        .with_envs([
            ("APP_ENV", "production"),
            ("SWAGGER_ENABLED", "true"),
            ("SWAGGER_ROUTE", "/docs"),
            ("SWAGGER_JSON_ROUTE", "/docs/spec.json"),
            ("SWAGGER_TITLE", "Custom Pets API"),
            ("SWAGGER_VERSION", "2.5.0"),
        ])
        .create();

    app.get(DEFAULT_ROUTE).await.assert_not_found();
    app.get(DEFAULT_JSON_ROUTE).await.assert_not_found();

    app.get("/docs")
        .await
        .assert_ok()
        .assert_see_html("<title>Custom Pets API</title>")
        .assert_see_html(r#"href="/docs/assets/swagger-ui.css""#)
        .assert_see_html(r#"url: "/docs/spec.json""#)
        .assert_dont_see("unpkg.com");

    app.get("/docs/assets/swagger-ui.css")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "text/css");

    app.get("/docs/spec.json")
        .await
        .assert_ok()
        .assert_json(json!({
            "info": {
                "title": "Custom Pets API",
                "version": "2.5.0"
            }
        }));
}

#[laravel::test]
async fn provider_allows_app_config_callback_overrides() {
    let app = configure()
        .with_env("SWAGGER_ENABLED", "false")
        .with_config(|config, _| {
            let swagger = config.section_mut::<SwaggerConfig>();
            swagger.enabled = true;
            swagger.title = Some("App Overridden API".to_owned());
        })
        .create();

    app.get(DEFAULT_ROUTE)
        .await
        .assert_ok()
        .assert_see_html("<title>App Overridden API</title>");

    app.get(DEFAULT_JSON_ROUTE)
        .await
        .assert_ok()
        .assert_json(json!({
            "info": {
                "title": "App Overridden API"
            }
        }));
}

#[laravel::test]
async fn provider_routes_can_be_linked_by_handler() {
    let app = configure().with_env("APP_ENV", "local").create();

    app.scope(async || {
        assert_eq!(
            route!(handlers::ui).unwrap(),
            "http://localhost/api/documentation"
        );
        assert_eq!(
            route!(handlers::openapi_json).unwrap(),
            "http://localhost/api/documentation/openapi.json"
        );
    })
    .await;
}

#[laravel::test]
async fn router_helper_registers_routes_when_enabled() {
    let config = SwaggerConfig::default()
        .with_enabled(true)
        .with_route("/swagger")
        .with_json_route("/swagger/openapi.json")
        .with_title("Router Helper API")
        .with_version("0.9.0");

    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_routing(move |routing, _| {
            routing.routes(move |route| {
                route.swagger(ApiDoc::openapi(), &config);
            });
        })
        .create();

    app.get("/swagger")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "text/html")
        .assert_see_html("<title>Router Helper API</title>")
        .assert_see_html(r#"href="/swagger/assets/swagger-ui.css""#)
        .assert_see_html(r#"url: "/swagger/openapi.json""#)
        .assert_dont_see("unpkg.com");

    app.get("/swagger/assets/swagger-ui-bundle.js")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "application/javascript");

    app.get("/swagger/openapi.json")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "application/json")
        .assert_json(json!({
            "info": {
                "title": "Router Helper API",
                "version": "0.9.0"
            }
        }));
}

#[laravel::test]
async fn router_helper_registers_nothing_when_disabled() {
    let config = SwaggerConfig::default().with_enabled(false);

    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_routing(move |routing, _| {
            routing.routes(move |route| {
                route.swagger(ApiDoc::openapi(), &config);
            });
        })
        .create();

    app.get(DEFAULT_ROUTE).await.assert_not_found();
    app.get(DEFAULT_JSON_ROUTE).await.assert_not_found();
}

mod prelude_smoke {
    use laravel::testing::prelude::*;
    use laravel_rust_swagger::prelude::*;

    #[derive(ToSchema)]
    #[allow(dead_code)]
    struct Item {
        id: u64,
    }

    #[LRS::path(
        get,
        path = "/api/items",
        responses((status = 200, description = "List items", body = [Item]))
    )]
    #[allow(dead_code)]
    fn list_items() {}

    #[derive(OpenApi)]
    #[openapi(
        paths(list_items),
        components(schemas(Item)),
        info(title = "Prelude API", version = "0.1.0")
    )]
    struct PreludeDoc;

    #[laravel::test]
    async fn prelude_reexports_work_without_separate_utoipa_imports() {
        let app = Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_providers(|providers| {
                providers.add(SwaggerServiceProvider::from_openapi::<PreludeDoc>());
            })
            .create();

        app.get(DEFAULT_JSON_ROUTE)
            .await
            .assert_ok()
            .assert_json(json!({
                "info": { "title": "Prelude API", "version": "0.1.0" },
                "paths": { "/api/items": {} }
            }));
    }
}

mod lrs_doc_macro_smoke {
    use laravel::testing::prelude::*;
    use laravel_rust_swagger::prelude::*;

    #[derive(ToSchema)]
    #[allow(dead_code)]
    struct DemoItem {
        id: u64,
        label: String,
    }

    mod nested {
        use super::*;

        #[LRS::path(
            get,
            path = "/api/demo",
            responses((status = 200, description = "Show demo item", body = DemoItem))
        )]
        #[allow(dead_code)]
        pub fn show() {}

        #[LRS::path(
            get,
            path = "/api/ping",
            responses((status = 200, description = "Ping"))
        )]
        #[allow(dead_code)]
        pub fn ping() {}
    }

    lrs_doc! {
        pub FullApiDoc,
        paths: [nested::show, nested::ping],
        schemas: [DemoItem],
    }

    lrs_doc! {
        PathsOnlyDoc,
        paths: [nested::ping],
    }

    lrs_doc! {
        pub RichApiDoc,
        info: (title = "Demo Service", version = "2.3.4", description = "Demo API description"),
        paths: [nested::show, nested::ping],
        schemas: [DemoItem],
        servers: [
            ("http://localhost:8000", "Local"),
            ("https://api.example.com", "Production"),
        ],
        tags: [
            ("Demo", "Demo endpoints"),
            ("System", "Health endpoints"),
        ],
    }

    lrs_doc! {
        PartialInfoDoc,
        paths: [nested::ping],
        info: (title = "Title Only API"),
        tags: [("Health", "Health check")],
    }

    #[laravel::test]
    async fn lrs_doc_with_paths_and_schemas_generates_valid_spec() {
        let app = Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_providers(|providers| {
                providers.add(SwaggerServiceProvider::from_openapi::<FullApiDoc>());
            })
            .create();

        app.get(DEFAULT_JSON_ROUTE)
            .await
            .assert_ok()
            .assert_json(json!({
                "paths": {
                    "/api/demo": {
                        "get": {
                            "responses": {
                                "200": { "description": "Show demo item" }
                            }
                        }
                    },
                    "/api/ping": {
                        "get": {
                            "responses": {
                                "200": { "description": "Ping" }
                            }
                        }
                    }
                },
                "components": {
                    "schemas": {
                        "DemoItem": {
                            "type": "object"
                        }
                    }
                }
            }));
    }

    #[laravel::test]
    async fn lrs_doc_without_schemas_generates_valid_spec() {
        let app = Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_providers(|providers| {
                providers.add(SwaggerServiceProvider::from_openapi::<PathsOnlyDoc>());
            })
            .create();

        app.get(DEFAULT_JSON_ROUTE)
            .await
            .assert_ok()
            .assert_json(json!({
                "paths": {
                    "/api/ping": {
                        "get": {
                            "responses": {
                                "200": { "description": "Ping" }
                            }
                        }
                    }
                }
            }));
    }

    #[laravel::test]
    async fn lrs_doc_includes_info_servers_and_tags_in_openapi_json() {
        let app = Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_providers(|providers| {
                providers.add(SwaggerServiceProvider::from_openapi::<RichApiDoc>());
            })
            .create();

        app.get(DEFAULT_JSON_ROUTE)
            .await
            .assert_ok()
            .assert_json(json!({
                "info": {
                    "title": "Demo Service",
                    "version": "2.3.4",
                    "description": "Demo API description"
                },
                "servers": [
                    { "url": "http://localhost:8000", "description": "Local" },
                    { "url": "https://api.example.com", "description": "Production" }
                ],
                "tags": [
                    { "name": "Demo", "description": "Demo endpoints" },
                    { "name": "System", "description": "Health endpoints" }
                ],
                "paths": {
                    "/api/demo": {},
                    "/api/ping": {}
                },
                "components": {
                    "schemas": {
                        "DemoItem": { "type": "object" }
                    }
                }
            }));
    }

    #[laravel::test]
    async fn lrs_doc_supports_partial_info_and_any_field_order() {
        let app = Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_providers(|providers| {
                providers.add(SwaggerServiceProvider::from_openapi::<PartialInfoDoc>());
            })
            .create();

        app.get(DEFAULT_JSON_ROUTE)
            .await
            .assert_ok()
            .assert_json(json!({
                "info": {
                    "title": "Title Only API"
                },
                "tags": [
                    { "name": "Health", "description": "Health check" }
                ],
                "paths": {
                    "/api/ping": {}
                }
            }));
    }
}
