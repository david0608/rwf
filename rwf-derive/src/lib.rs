use proc_macro::TokenStream;
use proc_macro2;
use quote::{format_ident, quote, ToTokens};
use syn::{self, parse2, FnArg, ReturnType};

#[proc_macro_attribute]
pub fn step(_attr: TokenStream, item: TokenStream) -> TokenStream {
    expand_step(item.into()).into()
}

fn expand_step(input: proc_macro2::TokenStream) -> proc_macro2::TokenStream {
    let function = parse2::<syn::ItemFn>(input).unwrap();
    let vis = function.vis;
    let step_name = &function.sig.ident;
    let step_handler_name = format_ident!("_{}_handler", step_name);

    let (context_name, local_context_trait) = {
        let arg = function.sig.inputs.first().unwrap();
        if let FnArg::Typed(pt) = arg {
            (pt.pat.clone(), pt.ty.clone())
        }
        else {
            panic!("Invalid argument format: {}", arg.to_token_stream());
        }
    };

    let global_context_trait = {
        let ret = &function.sig.output;
        if let ReturnType::Type(_, ty) = ret {
            ty.clone()
        }
        else {
            panic!("Invalid return format: {}", ret.to_token_stream());
        }
    };

    let block = &function.block;

    quote! {
        #vis fn #step_handler_name<C, CC>(#context_name: Arc<Mutex<C>>) -> Pin<Box<dyn Future<Output = Option<Step<CC>>> + Send>>
        where
            C: #local_context_trait + Send + 'static,
            CC: #global_context_trait + Send + 'static,
        {
            Box::pin(async move #block)
        }

        #vis fn #step_name<C: #global_context_trait + Send + 'static>() -> Step<C> {
            Step::new(stringify!(#step_name), #step_handler_name)
        }
    }
        .into()
}

#[cfg(test)]
mod tests {
    use quote::quote;
    use super::*;

    #[test]
    fn test_expand_step() {
        let expanded = expand_step(
            quote! {
                pub fn on(context: OnT) -> LedT {
                    {
                        let mut context = context.lock().await;
                        context.off();
                    }
                    Some(off())
                }
            }
        );
        let expect = quote! {
            pub fn _on_handler<C, CC>(context: Arc<Mutex<C>>) -> Pin<Box<dyn Future<Output = Option<Step<CC>>> + Send>>
            where
                C: OnT + Send + 'static,
                CC: LedT + Send + 'static,
            {
                Box::pin(async move {
                    {
                        let mut context = context.lock().await;
                        context.off();
                    }
                    Some(off())
                })
            }

            pub fn on<C: LedT + Send + 'static>() -> Step<C> {
                Step::new(stringify!(on), _on_handler)
            }
        };
        assert_eq!(expanded.to_string(), expect.to_string());
    }
}
