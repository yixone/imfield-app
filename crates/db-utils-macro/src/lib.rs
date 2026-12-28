use heck::ToUpperCamelCase;
use proc_macro::{Span, TokenStream};
use quote::quote;
use syn::{Data, DataStruct, DeriveInput, Ident, LitStr};

#[proc_macro_derive(DbSchema, attributes(schema))]
pub fn derive_schema(input: TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as syn::DeriveInput);

    match _derive_schema(&input) {
        Ok(ts) => ts,
        Err(e) => e.to_compile_error().into(),
    }
}

fn _derive_schema(input: &DeriveInput) -> syn::Result<TokenStream> {
    match &input.data {
        Data::Struct(data_struct) => _derive_schema_from_struct(input, data_struct),
        _ => Err(syn::Error::new_spanned(
            input,
            "`derive` is supported only for structs",
        )),
    }
}

fn _derive_schema_from_struct(input: &DeriveInput, str: &DataStruct) -> syn::Result<TokenStream> {
    let attrs = parse_schema_attributes(input)?;

    let iden = build_iden(input, &attrs.sql_name, str)?;

    Ok(quote! {
        #iden
    }
    .into())
}

fn build_iden(
    input: &DeriveInput,
    table_name: &str,
    str: &DataStruct,
) -> syn::Result<proc_macro2::TokenStream> {
    let ident = &input.ident;
    let iden_ident = Ident::new(&format!("{}Iden", ident), Span::call_site().into());

    let fields = str
        .fields
        .iter()
        .map(|f| {
            let ident = f.ident.clone().unwrap();

            Ident::new(
                &ident.to_string().to_upper_camel_case(),
                Span::call_site().into(),
            )
        })
        .collect::<Vec<_>>();

    Ok(quote! {
        #[derive(sea_query::Iden)]
        pub enum #iden_ident {
            #(#fields),*
        }

        impl imfield_db_utils::IdenExt for #iden_ident {
            const TABLE: &'static str = #table_name;

            fn all() -> Vec<Self> {
                vec![#(Self::#fields),*]
            }
        }
    })
}

struct SchemaAttributes {
    sql_name: String,
}

fn parse_schema_attributes(input: &DeriveInput) -> syn::Result<SchemaAttributes> {
    let mut sql_name: Option<String> = None;

    for attr in &input.attrs {
        if attr.path().is_ident("schema") {
            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("name") {
                    let value = meta.value()?;
                    let s: LitStr = value.parse()?;

                    sql_name = Some(s.value());
                };
                Ok(())
            })?;
        }
    }

    let attributes = SchemaAttributes {
        sql_name: sql_name.ok_or(syn::Error::new_spanned(
            input,
            "The SQL table name must be specified",
        ))?,
    };

    Ok(attributes)
}
