use proc_macro::TokenStream;
use quote::quote;
use syn::{Attribute, ImplItem, ItemImpl, ItemStruct, parse_macro_input};

#[proc_macro_attribute]
pub fn controller(attr: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as ItemStruct);
    let name = &input.ident;
    let vis = &input.vis;
    let generics = &input.generics;
    let (fields, semi) = match &input.fields {
        syn::Fields::Unit => (quote! {}, quote! { ; }),
        syn::Fields::Named(fields) => (quote! { #fields }, quote! {}),
        syn::Fields::Unnamed(fields) => (quote! { #fields }, quote! {}),
    };

    let attr_str = attr.to_string().trim().to_string();
    let prefix = if attr_str.contains("prefix =") || attr_str.contains("prefix=") {
        let eq_pos = attr_str.find('=').unwrap();
        let val_start = &attr_str[eq_pos + 1..];
        let val_start = val_start.trim();
        if val_start.starts_with('"') {
            let inner = &val_start[1..];
            if let Some(end) = inner.find('"') {
                inner[..end].to_string()
            } else {
                String::new()
            }
        } else {
            String::new()
        }
    } else if attr_str.starts_with('"') {
        let inner = &attr_str[1..];
        if let Some(end) = inner.find('"') {
            inner[..end].to_string()
        } else {
            String::new()
        }
    } else {
        String::new()
    };

    let output = quote! {
        #vis struct #name #generics #fields #semi

        impl ::nouter::core::Controller for #name #generics {
            fn prefix() -> Option<&'static str> {
                Some(#prefix)
            }
        }
    };

    output.into()
}

#[proc_macro_attribute]
pub fn injectable(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as ItemStruct);
    let name = &input.ident;
    let generics = &input.generics;

    let output = quote! {
        #input

        impl ::nouter::core::Injectable for #name #generics {
            fn construct(_registry: &::nouter::core::ProviderRegistry) -> std::sync::Arc<Self> {
                std::sync::Arc::new(Self::default())
            }
        }
    };

    output.into()
}

#[proc_macro_attribute]
pub fn dto(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let mut input = parse_macro_input!(item as ItemStruct);

    input.attrs.push(syn::parse_quote! {
        #[derive(serde::Serialize, serde::Deserialize)]
    });

    input.attrs.push(syn::parse_quote! {
        #[derive(validator::Validate)]
    });

    let output = quote! { #input };

    output.into()
}

#[proc_macro_attribute]
pub fn module(attr: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as ItemStruct);
    let name = &input.ident;
    let vis = &input.vis;
    let generics = &input.generics;

    let attr_str = attr.to_string().replace(' ', "").replace('\n', "").replace('\r', "");

    let mut controllers: Vec<String> = Vec::new();
    let mut providers: Vec<String> = Vec::new();
    let mut imports: Vec<String> = Vec::new();
    let mut middleware: Vec<String> = Vec::new();

    if let Some(start) = attr_str.find("controllers=[") {
        let rest = &attr_str[start + "controllers=[".len()..];
        if let Some(end) = rest.find(']') {
            let items = &rest[..end];
            controllers = items
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
        }
    }

    if let Some(start) = attr_str.find("providers=[") {
        let rest = &attr_str[start + "providers=[".len()..];
        if let Some(end) = rest.find(']') {
            let items = &rest[..end];
            providers = items
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
        }
    }

    if let Some(start) = attr_str.find("imports=[") {
        let rest = &attr_str[start + "imports=[".len()..];
        if let Some(end) = rest.find(']') {
            let items = &rest[..end];
            imports = items
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
        }
    }

    if let Some(start) = attr_str.find("middleware=[") {
        let rest = &attr_str[start + "middleware=[".len()..];
        if let Some(end) = rest.find(']') {
            let items = &rest[..end];
            middleware = items
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
        }
    }

    let controller_types: Vec<syn::Ident> = controllers
        .iter()
        .filter_map(|s| syn::parse_str::<syn::Ident>(s).ok())
        .collect();
    let provider_types: Vec<syn::Ident> = providers
        .iter()
        .filter_map(|s| syn::parse_str::<syn::Ident>(s).ok())
        .collect();
    let import_types: Vec<syn::Ident> = imports
        .iter()
        .filter_map(|s| syn::parse_str::<syn::Ident>(s).ok())
        .collect();
    let middleware_types: Vec<syn::Ident> = middleware
        .iter()
        .filter_map(|s| syn::parse_str::<syn::Ident>(s).ok())
        .collect();

    let controller_entries = controller_types.iter().map(|t| {
        quote! { ::nouter::core::ControllerEntry::new::<#t>() }
    });
    let provider_entries = provider_types.iter().map(|t| {
        quote! { ::nouter::core::ProviderEntry::new::<#t>() }
    });
    let import_entries = import_types.iter().map(|t| {
        quote! { ::nouter::core::ModuleEntry::new::<#t>() }
    });
    let middleware_entries = middleware_types.iter().map(|t| {
        quote! { ::nouter::core::MiddlewareEntry::new::<#t>() }
    });

    let output = quote! {
        #vis struct #name #generics;

        impl ::nouter::core::Module for #name #generics {
            fn controllers() -> Vec<::nouter::core::ControllerEntry> {
                vec![#(#controller_entries),*]
            }

            fn providers() -> Vec<::nouter::core::ProviderEntry> {
                vec![#(#provider_entries),*]
            }

            fn imports() -> Vec<::nouter::core::ModuleEntry> {
                vec![#(#import_entries),*]
            }

            fn middleware() -> Vec<::nouter::core::MiddlewareEntry> {
                vec![#(#middleware_entries),*]
            }

            fn guards() -> Vec<::nouter::core::GuardEntry> {
                Vec::new()
            }

            fn interceptors() -> Vec<::nouter::core::InterceptorEntry> {
                Vec::new()
            }

            fn pipes() -> Vec<::nouter::core::PipeEntry> {
                Vec::new()
            }

            fn exception_filters() -> Vec<::nouter::core::ExceptionFilterEntry> {
                Vec::new()
            }
        }
    };

    output.into()
}

fn extract_path_from_attr(attrs: &[Attribute]) -> Option<String> {
    for attr in attrs {
        let path = attr.path();
        let name = path.get_ident().map(|i| i.to_string()).unwrap_or_default();
        if matches!(
            name.as_str(),
            "get" | "post" | "put" | "delete" | "patch" | "options" | "head"
        ) {
            if let Ok(meta) = attr.meta.require_name_value() {
                if let syn::Expr::Lit(expr_lit) = &meta.value {
                    if let syn::Lit::Str(lit_str) = &expr_lit.lit {
                        return Some(lit_str.value());
                    }
                }
            }

            if let Ok(meta) = attr.meta.require_list() {
                let tokens_str = meta.tokens.to_string();
                let tokens_str = tokens_str.trim();
                
                if tokens_str.starts_with('"') && tokens_str.ends_with('"') {
                    return Some(tokens_str[1..tokens_str.len() - 1].to_string());
                }
                
                if let Ok(expr) = syn::parse2::<syn::Expr>(meta.tokens.clone()) {
                    if let syn::Expr::Lit(expr_lit) = expr {
                        if let syn::Lit::Str(lit_str) = expr_lit.lit {
                            return Some(lit_str.value());
                        }
                    }
                }
            }
        }
    }
    None
}

fn extract_method_from_attr(attrs: &[Attribute]) -> Option<String> {
    for attr in attrs {
        let path = attr.path();
        let name = path.get_ident().map(|i| i.to_string()).unwrap_or_default();
        if matches!(
            name.as_str(),
            "get" | "post" | "put" | "delete" | "patch" | "options" | "head"
        ) {
            return Some(name.to_uppercase());
        }
    }
    None
}

fn is_route_attr(attr: &Attribute) -> bool {
    let path = attr.path();
    let name = path.get_ident().map(|i| i.to_string()).unwrap_or_default();
    matches!(
        name.as_str(),
        "get" | "post" | "put" | "delete" | "patch" | "options" | "head"
    )
}

#[proc_macro_attribute]
pub fn routes(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let mut input = parse_macro_input!(item as ItemImpl);
    let self_type = &input.self_ty;

    let mut route_registrations: Vec<proc_macro2::TokenStream> = Vec::new();

    for item in input.items.iter() {
        if let ImplItem::Fn(method) = item {
            if let Some(method_name) = extract_method_from_attr(&method.attrs) {
                if let Some(path) = extract_path_from_attr(&method.attrs) {
                    let fn_name = &method.sig.ident;
                    let route_fn = match method_name.as_str() {
                        "GET" => quote! { .route(#path, axum::routing::get(Self::#fn_name)) },
                        "POST" => quote! { .route(#path, axum::routing::post(Self::#fn_name)) },
                        "PUT" => quote! { .route(#path, axum::routing::put(Self::#fn_name)) },
                        "DELETE" => quote! { .route(#path, axum::routing::delete(Self::#fn_name)) },
                        "PATCH" => quote! { .route(#path, axum::routing::patch(Self::#fn_name)) },
                        "OPTIONS" => {
                            quote! { .route(#path, axum::routing::options(Self::#fn_name)) }
                        }
                        "HEAD" => quote! { .route(#path, axum::routing::head(Self::#fn_name)) },
                        _ => quote! {},
                    };
                    route_registrations.push(route_fn);
                }
            }
        }
    }

    for item in input.items.iter_mut() {
        if let ImplItem::Fn(method) = item {
            method.attrs.retain(|attr| !is_route_attr(attr));
        }
    }

    let output = quote! {
        #input

        impl ::nouter::core::Routes for #self_type {
            fn register_routes(router: axum::Router) -> axum::Router {
                router
                    #(#route_registrations)*
            }
        }
    };

    output.into()
}

#[proc_macro_attribute]
pub fn get(_attr: TokenStream, item: TokenStream) -> TokenStream {
    item
}

#[proc_macro_attribute]
pub fn post(_attr: TokenStream, item: TokenStream) -> TokenStream {
    item
}

#[proc_macro_attribute]
pub fn put(_attr: TokenStream, item: TokenStream) -> TokenStream {
    item
}

#[proc_macro_attribute]
pub fn delete(_attr: TokenStream, item: TokenStream) -> TokenStream {
    item
}

#[proc_macro_attribute]
pub fn patch(_attr: TokenStream, item: TokenStream) -> TokenStream {
    item
}

#[proc_macro_attribute]
pub fn options(_attr: TokenStream, item: TokenStream) -> TokenStream {
    item
}

#[proc_macro_attribute]
pub fn head(_attr: TokenStream, item: TokenStream) -> TokenStream {
    item
}

#[proc_macro_attribute]
pub fn use_guards(_attr: TokenStream, item: TokenStream) -> TokenStream {
    item
}

#[proc_macro_attribute]
pub fn use_interceptors(_attr: TokenStream, item: TokenStream) -> TokenStream {
    item
}

#[proc_macro_attribute]
pub fn use_pipes(_attr: TokenStream, item: TokenStream) -> TokenStream {
    item
}

#[proc_macro_attribute]
pub fn use_filters(_attr: TokenStream, item: TokenStream) -> TokenStream {
    item
}
