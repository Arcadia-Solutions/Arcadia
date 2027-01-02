use proc_macro2::{Delimiter, Span, TokenStream, TokenTree};
use quote::{ToTokens as _, quote};
use syn::{
    Error, Expr, ExprLit, GenericArgument, ItemFn, Lit, LitInt, PathArguments, PathSegment, Result,
    ReturnType, Type,
};

/// `utoipa::path` for the handlers returning a `Reply<T, STATUS>`, directly or in a `Result`. The
/// successful response is documented from that type, and described by the `operation_id`, so
/// `responses(...)` is only needed for the other ones.
#[proc_macro_attribute]
pub fn api_path(
    attribute: proc_macro::TokenStream,
    handler: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    let handler = TokenStream::from(handler);
    let utoipa_attribute = document_reply(attribute.into(), handler.clone())
        .unwrap_or_else(|error| error.into_compile_error());
    // on error the handler is still emitted, so that the routes using it don't fail as well
    quote!(#utoipa_attribute #handler).into()
}

fn document_reply(attribute: TokenStream, handler: TokenStream) -> Result<TokenStream> {
    let handler: ItemFn = syn::parse2(handler)?;
    let (body, status) = match &handler.sig.output {
        ReturnType::Type(_, output) => reply_arguments(output)?,
        ReturnType::Default => None,
    }
    .ok_or_else(|| {
        Error::new_spanned(
            &handler.sig,
            "`api_path` documents a `Reply`, use `utoipa::path` for the handlers returning another type",
        )
    })?;

    let mut description = None;
    let mut other_responses = TokenStream::new();
    let mut other_arguments = Vec::new();
    for argument in split_on_commas(attribute) {
        match argument.as_slice() {
            [TokenTree::Ident(name), TokenTree::Group(responses)]
                if name == "responses" && responses.delimiter() == Delimiter::Parenthesis =>
            {
                other_responses = responses.stream();
            }
            _ => {
                if let [TokenTree::Ident(name), TokenTree::Punct(_), value @ ..] =
                    argument.as_slice()
                    && name == "operation_id"
                {
                    description = Some(value.iter().cloned().collect::<TokenStream>());
                }
                other_arguments.push(argument.into_iter().collect::<TokenStream>());
            }
        }
    }
    let description = description.ok_or_else(|| {
        Error::new(
            Span::call_site(),
            "`api_path` needs an `operation_id`, it describes the successful response",
        )
    })?;

    Ok(quote! {
        #[utoipa::path(
            #(#other_arguments,)*
            responses(
                (status = #status, description = #description, body = #body),
                #other_responses
            )
        )]
    })
}

fn split_on_commas(tokens: TokenStream) -> Vec<Vec<TokenTree>> {
    let mut arguments = vec![Vec::new()];
    for token in tokens {
        if matches!(&token, TokenTree::Punct(punct) if punct.as_char() == ',') {
            arguments.push(Vec::new());
        } else if let Some(argument) = arguments.last_mut() {
            argument.push(token);
        }
    }
    arguments.retain(|argument| !argument.is_empty());
    arguments
}

/// The `T` and `STATUS` of a `Reply<T, STATUS>` or a `Result<Reply<T, STATUS>>`.
fn reply_arguments(output: &Type) -> Result<Option<(&Type, LitInt)>> {
    let Type::Path(path) = output else {
        return Ok(None);
    };
    let Some(PathSegment {
        ident,
        arguments: PathArguments::AngleBracketed(arguments),
    }) = path.path.segments.last()
    else {
        return Ok(None);
    };
    let mut arguments = arguments.args.iter();
    let Some(GenericArgument::Type(first)) = arguments.next() else {
        return Ok(None);
    };
    if ident == "Result" {
        return reply_arguments(first);
    }
    if ident != "Reply" {
        return Ok(None);
    }
    let status = match arguments.next() {
        // the default of `Reply`
        None => LitInt::new("200", Span::call_site()),
        Some(GenericArgument::Const(Expr::Lit(ExprLit {
            lit: Lit::Int(status),
            ..
        }))) => status.clone(),
        Some(status) => {
            return Err(Error::new(
                status
                    .to_token_stream()
                    .into_iter()
                    .next()
                    .map_or_else(Span::call_site, |token| token.span()),
                "`api_path` needs the status of the `Reply` to be a number",
            ));
        }
    };
    Ok(Some((first, status)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn document(attribute: TokenStream, handler: TokenStream) -> String {
        match document_reply(attribute, handler) {
            Ok(tokens) => tokens.to_string(),
            Err(error) => error.to_string(),
        }
    }

    #[test]
    fn the_response_comes_from_the_signature() {
        assert_eq!(
            document(
                quote!(post, operation_id = "Create item", path = "/items"),
                quote!(
                    pub async fn exec() -> Result<Reply<Vec<Item>, 201>> {}
                ),
            ),
            quote! {
                #[utoipa::path(
                    post, operation_id = "Create item", path = "/items",
                    responses((status = 201, description = "Create item", body = Vec<Item>),)
                )]
            }
            .to_string()
        );
    }

    #[test]
    fn the_status_defaults_to_200_and_the_other_responses_are_kept() {
        assert_eq!(
            document(
                quote!(
                    get,
                    responses((status = 404, description = "Not found")),
                    operation_id = "Get item",
                ),
                quote!(
                    async fn exec() -> extractors::Reply<Item> {}
                ),
            ),
            quote! {
                #[utoipa::path(
                    get, operation_id = "Get item",
                    responses(
                        (status = 200, description = "Get item", body = Item),
                        (status = 404, description = "Not found")
                    )
                )]
            }
            .to_string()
        );
    }

    #[test]
    fn what_cannot_be_documented_is_refused() {
        let attribute = quote!(get, operation_id = "Get item");
        for output in [quote!(), quote!(-> Result<HttpResponse>)] {
            assert!(
                document(attribute.clone(), quote!(async fn exec() #output {}))
                    .contains("documents a `Reply`")
            );
        }
        assert!(
            document(
                attribute,
                quote!(
                    async fn exec() -> Reply<Item, CREATED> {}
                )
            )
            .contains("to be a number")
        );
        assert!(
            document(
                quote!(get),
                quote!(
                    async fn exec() -> Reply<Item> {}
                )
            )
            .contains("needs an `operation_id`")
        );
    }
}
