use crate::{
    Arcadia,
    extractors::MultipartForm,
    handlers::emojis::{
        extract_emoji_representation, validate_emoji_name, validate_emoji_representation,
    },
    middlewares::auth_middleware::Authdata,
    reply::Reply,
};
use actix_multipart::form::{bytes::Bytes, text::Text};
use actix_web::{HttpRequest, web::Data};
use arcadia_common::error::Result;
use arcadia_macros::api_path;
use arcadia_storage::{
    models::{emoji::Emoji, user::UserPermission},
    validation::Validate,
};
use utoipa::ToSchema;

#[derive(Debug, actix_multipart::form::MultipartForm, ToSchema)]
pub struct EditedEmojiForm {
    #[schema(value_type = i32)]
    pub id: Text<i32>,
    #[schema(value_type = String)]
    pub name: Text<String>,
    #[schema(value_type = Option<String>)]
    pub unicode_character: Option<Text<String>>,
    #[schema(value_type = Option<String>, format = Binary, content_media_type = "application/octet-stream")]
    pub image: Option<Bytes>,
}

impl Validate for EditedEmojiForm {
    fn validate(&self) -> Result<()> {
        validate_emoji_name(&self.name)?;
        let (unicode_character, image, _) =
            extract_emoji_representation(self.unicode_character.as_ref(), self.image.as_ref());
        // sending neither of them keeps the current representation
        if unicode_character.is_none() && image.is_none() {
            return Ok(());
        }
        validate_emoji_representation(self.unicode_character.as_ref(), self.image.as_ref())
    }
}

#[api_path(
    put,
    operation_id = "Edit emoji",
    tag = "Emojis",
    path = "/api/emojis",
    request_body(content = EditedEmojiForm, content_type = "multipart/form-data"),
    security(
      ("http" = ["Bearer"])
    ),
)]
pub async fn exec(
    form: MultipartForm<EditedEmojiForm>,
    arc: Data<Arcadia>,
    user: Authdata,
    req: HttpRequest,
) -> Result<Reply<Emoji>> {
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
        .update_emoji(
            form.id.0,
            name,
            unicode_character,
            image,
            image_mime_type.as_deref(),
        )
        .await?;

    Ok(Reply(emoji))
}
