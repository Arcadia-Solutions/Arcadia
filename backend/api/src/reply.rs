use crate::middlewares::side_effects::SideEffect;
use actix_web::{
    HttpMessage as _, HttpRequest, HttpResponse, Responder,
    body::BoxBody,
    http::{StatusCode, header::ContentType},
};
use serde::Serialize;
use std::any::Any;

/// Inserted in the request extensions by the side effects middleware, which then has to serialize
/// the data of the `Reply` answered by the handler.
pub(crate) struct DeferReplySerialization;

/// A JSON answer. Under the side effects middleware, its data is kept unserialized in the response
/// extensions until the middleware runs the response hooks on it and serializes it, inside the
/// envelope. On the routes without envelope, it is serialized as is and no response hook runs.
///
/// `STATUS` has to be a successful one: errors are answered with an `Err`.
pub struct Reply<T, const STATUS: u16 = 200>(pub T);

impl<T: Serialize + 'static, const STATUS: u16> Responder for Reply<T, STATUS> {
    type Body = BoxBody;

    #[expect(
        clippy::expect_used,
        reason = "the assertion above it already refuses the invalid statuses at compile time"
    )]
    fn respond_to(self, request: &HttpRequest) -> HttpResponse {
        const { assert!(200 <= STATUS && STATUS < 300, "a `Reply` is a success") };
        let mut response = HttpResponse::build(
            StatusCode::from_u16(STATUS).expect("STATUS is between 200 and 299"),
        );
        if !request.extensions().contains::<DeferReplySerialization>() {
            return response.json(self.0);
        }
        let mut response = response.content_type(ContentType::json()).finish();
        response
            .extensions_mut()
            .insert(Box::new(self.0) as Box<dyn ReplyData>);
        response
    }
}

/// The data of a `Reply`, with its type erased so that the middleware can reach it.
pub(crate) trait ReplyData: Any {
    fn serialize_in_envelope(&self, side_effects: &[SideEffect]) -> serde_json::Result<Vec<u8>>;
}

#[derive(Serialize)]
struct Envelope<'a, T> {
    side_effects: &'a [SideEffect],
    data: &'a T,
}

impl<T: Serialize + 'static> ReplyData for T {
    fn serialize_in_envelope(&self, side_effects: &[SideEffect]) -> serde_json::Result<Vec<u8>> {
        serde_json::to_vec(&Envelope {
            side_effects,
            data: self,
        })
    }
}

/// Takes the data of a `Reply` out of `response`. `None` when the response doesn't come from one.
pub(crate) fn take_reply_data<B>(response: &mut HttpResponse<B>) -> Option<Box<dyn ReplyData>> {
    response.extensions_mut().remove::<Box<dyn ReplyData>>()
}
