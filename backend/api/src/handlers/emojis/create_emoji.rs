use crate::{
    Arcadia,
    handlers::emojis::{
        extract_emoji_representation, validate_emoji_name, validate_emoji_representation,
    },
    middlewares::auth_middleware::Authdata,
};
use actix_multipart::form::{MultipartForm, bytes::Bytes, text::Text};
use actix_web::{HttpRequest, HttpResponse, web::Data};
use arcadia_common::error::Result;
use arcadia_storage::{
    models::{emoji::Emoji, user::UserPermission},
    validation::Validate,
};
use utoipa::ToSchema;

#[derive(Debug, MultipartForm, ToSchema)]
pub struct UserCreatedEmojiForm {
    #[schema(value_type = String)]
    pub name: Text<String>,
    #[schema(value_type = Option<String>)]
    pub unicode_character: Option<Text<String>>,
    #[schema(value_type = Option<String>, format = Binary, content_media_type = "application/octet-stream")]
    pub image: Option<Bytes>,
}

impl Validate for UserCreatedEmojiForm {
    fn validate(&self) -> Result<()> {
        validate_emoji_name(&self.name)?;
        validate_emoji_representation(self.unicode_character.as_ref(), self.image.as_ref())
    }
}

#[utoipa::path(
    post,
    operation_id = "Create emoji",
    tag = "Emojis",
    path = "/api/emojis",
    request_body(content = UserCreatedEmojiForm, content_type = "multipart/form-data"),
    security(
      ("http" = ["Bearer"])
    ),
    responses(
        (status = 201, description = "Successfully created the emoji", body=Emoji),
    )
)]
pub async fn exec(
    form: MultipartForm<UserCreatedEmojiForm>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<HttpResponse> {
    form.validate()?;

    arc.pool
        .require_permission(user.sub, &UserPermission::EditArcadiaSettings, req.path())
        .await?;

    let (unicode_character, image, image_mime_type) =
        extract_emoji_representation(form.unicode_character.as_ref(), form.image.as_ref());

    // trimmed so that a name only differing by surrounding whitespace collides with the unique index
    let name = form.name.trim();
    let emoji = arc
        .pool
        .create_emoji(name, unicode_character, image, image_mime_type.as_deref())
        .await?;

    Ok(HttpResponse::Created().json(emoji))
}
