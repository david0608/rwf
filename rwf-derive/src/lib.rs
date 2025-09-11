use proc_macro::TokenStream;
use quote::{format_ident, quote, ToTokens};
use syn::{self, FnArg, ReturnType};

#[proc_macro_attribute]
pub fn step(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let function = syn::parse_macro_input!(item as syn::ItemFn);

    let vis = function.vis;

    let step_name = &function.sig.ident;
    let step_handler_name = format_ident!("_{}_handler", step_name);

    let (context_name, local_context_trait) = {
        let arg = function.sig.inputs.first().unwrap();
        if let FnArg::Typed(pt) = arg {
            (pt.pat.to_token_stream(), pt.ty.to_token_stream())
        }
        else {
            panic!("Invalid argument format: {}", arg.to_token_stream());
        }
    };

    let global_context_trait = {
        let ret = &function.sig.output;
        if let ReturnType::Type(_, ty) = ret {
            ty.to_token_stream()
        }
        else {
            panic!("Invalid return format: {}", ret.to_token_stream());
        }
    };

    let block = &function.block.to_token_stream();

    quote! {
        #vis fn #step_handler_name<C, CC>(#context_name: Arc<Mutex<C>>) -> Pin<Box<dyn Future<Output = Option<Step<CC>>> + Send>>
        where
            C: #local_context_trait + Send + 'static,
            CC: #global_context_trait + Send + 'static,
        {
            Box::pin(async move {
                #block
            })
        }

        #vis fn #step_name<C: #global_context_trait + Send + 'static>() -> Step<C> {
            Step::new(stringify!(#step_name), #step_handler_name)
        }
    }
        .into()
}
