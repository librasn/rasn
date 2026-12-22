use rasn_derive_impl::{asn_type_derive_inner, decode_derive_inner, encode_derive_inner};
use syn::DeriveInput;

fn for_each_derive(input: DeriveInput, check: impl Fn(syn::Result<proc_macro2::TokenStream>)) {
    for derive_fn in [
        asn_type_derive_inner,
        encode_derive_inner,
        decode_derive_inner,
    ] {
        check(derive_fn(input.clone()));
    }
}

#[test]
fn rejects_unknown_automatic_tags_on_choice_variant() {
    let input: DeriveInput = syn::parse_quote! {
        #[rasn(choice)]
        enum MisplacedFlagChoice {
            #[rasn(tag(0), automatic_tags)]
            First(u8),
            #[rasn(tag(1))]
            Second(u16),
        }
    };

    for_each_derive(input, |res| {
        let err = res.expect_err("expected unknown variant attribute error");
        assert!(
            err.to_string().contains("automatic_tags"),
            "expected error to mention automatic_tags, got: {err}"
        );
    });
}

#[test]
fn accepts_container_automatic_tags_and_non_rasn_attrs() {
    let input: DeriveInput = syn::parse_quote! {
        #[rasn(choice, automatic_tags)]
        enum ValidAutoTaggedChoice {
            #[allow(dead_code)]
            First(u8),
            #[doc = "second variant"]
            Second(u16),
        }
    };

    for_each_derive(input, |res| {
        res.expect("expected valid choice attributes to succeed");
    });
}
