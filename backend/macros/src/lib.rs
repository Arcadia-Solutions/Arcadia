use proc_macro2::{Delimiter, Ident, Span, TokenStream, TokenTree};
use quote::{ToTokens as _, quote};
use syn::{
    Error, Expr, ExprLit, FnArg, GenericArgument, ItemFn, Lit, LitInt, PathArguments, PathSegment,
    Result, ReturnType, Type,
};

/// `utoipa::path` for the handlers, which also generates the `Route` that the plugins hook.
///
/// When the handler returns a `Reply<T, STATUS>`, directly or in a `Result`, the successful response
/// is documented from that type, and described by the `operation_id`, so `responses(...)` is only
/// needed for the other ones. It is required when the handler returns another type.
///
/// The types of `Route` come from the signature as well: the `T` of the `Json`, `MultipartForm`,
/// `Query` or `QsQuery` arguments, and of the `Reply`.
#[proc_macro_attribute]
pub fn api_path(
    attribute: proc_macro::TokenStream,
    handler: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    let handler = TokenStream::from(handler);
    let attribute = TokenStream::from(attribute);
    let utoipa_attribute = document_reply(attribute.clone(), handler.clone())
        .unwrap_or_else(|error| error.into_compile_error());
    let route = hookable_route(attribute, handler.clone())
        .unwrap_or_else(|error| error.into_compile_error());
    // on error the handler is still emitted, so that the routes using it don't fail as well
    quote!(#utoipa_attribute #handler #route).into()
}

fn document_reply(attribute: TokenStream, handler: TokenStream) -> Result<TokenStream> {
    let handler: ItemFn = syn::parse2(handler)?;
    let Some((body, status)) = handler_reply(&handler)? else {
        let has_responses = split_on_commas(attribute.clone()).iter().any(
            |argument| matches!(argument.first(), Some(TokenTree::Ident(name)) if name == "responses"),
        );
        if !has_responses {
            return Err(Error::new_spanned(
                &handler.sig,
                "`api_path` only documents a `Reply`, the handlers returning another type need `responses(...)`",
            ));
        }
        return Ok(quote!(#[utoipa::path(#attribute)]));
    };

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

/// The `Route` of the handler, with the types that its hooks receive.
fn hookable_route(attribute: TokenStream, handler: TokenStream) -> Result<TokenStream> {
    let handler: ItemFn = syn::parse2(handler)?;
    let arguments = split_on_commas(attribute);
    let Some([TokenTree::Ident(method)]) = arguments.first().map(Vec::as_slice) else {
        return Err(Error::new(
            Span::call_site(),
            "`api_path` has to start with the method",
        ));
    };
    let method = Ident::new(&method.to_string().to_uppercase(), method.span());
    let pattern = arguments
        .iter()
        .find_map(|argument| match argument.as_slice() {
            [TokenTree::Ident(name), TokenTree::Punct(_), value @ ..] if name == "path" => {
                Some(value.iter().cloned().collect::<TokenStream>())
            }
            _ => None,
        })
        .ok_or_else(|| Error::new(Span::call_site(), "`api_path` needs a `path`"))?;

    let body = extracted_type(&handler, &["Json", "MultipartForm"]).map(|body| {
        quote! {
            impl crate::plugins::HasBody for Route {
                type Body = #body;
            }
        }
    });
    let query = extracted_type(&handler, &["Query", "QsQuery"]).map(|query| {
        quote! {
            impl crate::plugins::HasQuery for Route {
                type Query = #query;
            }
        }
    });
    let response = handler_reply(&handler)?.map(|(response, _)| {
        quote! {
            impl crate::plugins::HasResponse for Route {
                type Response = #response;
            }
        }
    });

    Ok(quote! {
        /// The route of this handler, for the hooks of the plugins.
        pub struct Route;

        impl crate::plugins::Route for Route {
            const METHOD: ::actix_web::http::Method = ::actix_web::http::Method::#method;
            const PATTERN: &'static str = #pattern;
        }

        #body
        #query
        #response
    })
}

/// The `T` of the argument of `handler` which is one of these `extractors`.
fn extracted_type<'a>(handler: &'a ItemFn, extractors: &[&str]) -> Option<&'a Type> {
    handler.sig.inputs.iter().find_map(|argument| {
        let FnArg::Typed(argument) = argument else {
            return None;
        };
        let Type::Path(path) = &*argument.ty else {
            return None;
        };
        let PathSegment {
            ident,
            arguments: PathArguments::AngleBracketed(arguments),
        } = path.path.segments.last()?
        else {
            return None;
        };
        match arguments.args.first() {
            Some(GenericArgument::Type(extracted))
                if extractors.iter().any(|extractor| ident == extractor) =>
            {
                Some(extracted)
            }
            _ => None,
        }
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

/// The `T` and `STATUS` of the `Reply` that `handler` returns, `None` when it returns another type.
fn handler_reply(handler: &ItemFn) -> Result<Option<(&Type, LitInt)>> {
    match &handler.sig.output {
        ReturnType::Type(_, output) => reply_arguments(output),
        ReturnType::Default => Ok(None),
    }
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
    fn another_type_than_a_reply_keeps_its_documented_responses() {
        let attribute = quote!(
            get,
            operation_id = "Get file",
            responses((status = 200, description = "The file"))
        );
        assert_eq!(
            document(
                attribute.clone(),
                quote!(
                    async fn exec() -> Result<HttpResponse> {}
                )
            ),
            quote!(#[utoipa::path(#attribute)]).to_string()
        );
    }

    fn route(attribute: TokenStream, handler: TokenStream) -> String {
        match hookable_route(attribute, handler) {
            Ok(tokens) => tokens.to_string(),
            Err(error) => error.to_string(),
        }
    }

    #[test]
    fn the_route_has_the_types_of_the_signature() {
        assert_eq!(
            route(
                quote!(post, operation_id = "Create item", path = "/items"),
                quote!(
                    pub async fn exec(
                        mut form: extractors::Json<Vec<Item>>,
                        arc: Data<Arcadia>,
                        query: QsQuery<Search>,
                    ) -> Result<Reply<Item, 201>> {
                    }
                ),
            ),
            quote! {
                /// The route of this handler, for the hooks of the plugins.
                pub struct Route;

                impl crate::plugins::Route for Route {
                    const METHOD: ::actix_web::http::Method = ::actix_web::http::Method::POST;
                    const PATTERN: &'static str = "/items";
                }

                impl crate::plugins::HasBody for Route {
                    type Body = Vec<Item>;
                }

                impl crate::plugins::HasQuery for Route {
                    type Query = Search;
                }

                impl crate::plugins::HasResponse for Route {
                    type Response = Item;
                }
            }
            .to_string()
        );
    }

    #[test]
    fn the_route_only_has_what_can_be_hooked() {
        let route = route(
            quote!(get, path = "/files/{id}"),
            quote!(
                async fn exec(id: Path<i32>) -> Result<HttpResponse> {}
            ),
        );
        assert!(route.contains("crate :: plugins :: Route for Route"));
        assert!(!route.contains("Has"), "{route}");
    }

    #[test]
    fn a_route_needs_a_method_and_a_path() {
        let handler = quote!(
            async fn exec() -> Reply<Item> {}
        );
        assert!(
            route(quote!(path = "/items", get), handler.clone()).contains("start with the method")
        );
        assert!(route(quote!(get), handler).contains("needs a `path`"));
    }

    #[test]
    fn what_cannot_be_documented_is_refused() {
        let attribute = quote!(get, operation_id = "Get item");
        for output in [quote!(), quote!(-> Result<HttpResponse>)] {
            assert!(
                document(attribute.clone(), quote!(async fn exec() #output {}))
                    .contains("only documents a `Reply`")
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
