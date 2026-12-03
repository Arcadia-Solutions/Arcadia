use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    info(title = "arcadia-tracker API"),
    paths(crate::announce::handlers::announce::handle_announce::exec)
)]
pub struct ApiDoc;
