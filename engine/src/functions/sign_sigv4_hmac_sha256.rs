use crate::{CompiledFunction, FunctionDefinition, FunctionParam, Type};
use std::iter;

#[derive(Debug, Default)]
/// Defines Cloudflare's `sign_sigv4_hmac_sha256` function.
pub struct SignSigv4HmacSha256Function {}

impl FunctionDefinition for SignSigv4HmacSha256Function {
    fn check_param(
        &self,
        _: &crate::ParserSettings,
        params: &mut dyn ExactSizeIterator<Item = FunctionParam<'_>>,
        next_param: &FunctionParam<'_>,
        _: Option<&mut super::FunctionDefinitionContext>,
    ) -> Result<(), super::FunctionParamError> {
        // `input` must be a byte string
        // `secret` must be a byte string
        // `timestamp` must be an integer
        // `region` must be a byte string
        // `service` must be a byte string
        // `prefix` must be a byte string
        // `terminator` must be a byte string
        match params.len() {
            2 => next_param.expect_val_type(iter::once(Type::Int.into()))?,
            0 | 1 | 3 | 4 | 5 | 6 => {
                next_param.expect_val_type(iter::once(Type::Bytes.into()))?;
            }
            _ => unreachable!(),
        }
        Ok(())
    }

    fn return_type(
        &self,
        _: &mut dyn ExactSizeIterator<Item = FunctionParam<'_>>,
        _: Option<&super::FunctionDefinitionContext>,
    ) -> Type {
        Type::Bytes
    }

    fn arg_count(&self) -> (usize, Option<usize>) {
        (7, Some(0))
    }

    fn compile(
        &self,
        _: &mut dyn ExactSizeIterator<Item = FunctionParam<'_>>,
        _: Option<super::FunctionDefinitionContext>,
    ) -> CompiledFunction {
        unimplemented!()
    }
}
