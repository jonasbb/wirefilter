use crate::{CompiledFunction, FunctionDefinition, FunctionParam, Type};
use std::iter;

/// Formats a Unix timestamp as UTC text.
#[derive(Debug, Default)]
pub struct FormatDateFunction {}

impl FunctionDefinition for FormatDateFunction {
    fn check_param(
        &self,
        _: &crate::ParserSettings,
        params: &mut dyn ExactSizeIterator<Item = FunctionParam<'_>>,
        next_param: &FunctionParam<'_>,
        _: Option<&mut super::FunctionDefinitionContext>,
    ) -> Result<(), super::FunctionParamError> {
        match params.len() {
            0 => next_param.expect_val_type(iter::once(Type::Int.into()))?,
            1 => {
                next_param
                    .arg_kind()
                    .expect(super::FunctionArgKind::Literal)?;
                next_param.expect_val_type(iter::once(Type::Bytes.into()))?;
                next_param.expect_const_value::<&crate::BytesExpr, _>(|format| {
                    let format = std::str::from_utf8(format)
                        .map_err(|_| "format must be a valid UTF-8 string".to_string())?;
                    let mut chars = format.as_bytes().iter().copied();
                    while let Some(ch) = chars.next() {
                        if ch == b'%' {
                            match chars.next() {
                                Some(b'%') | Some(b'Y') | Some(b'm') | Some(b'd') | Some(b'H')
                                | Some(b'M') | Some(b'S') => {}
                                Some(_) => {
                                    return Err("unsupported format directive".to_string());
                                }
                                None => return Err("format must not end with '%'".to_string()),
                            }
                        }
                    }
                    Ok(())
                })?;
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
        (2, Some(0))
    }

    fn compile(
        &self,
        _: &mut dyn ExactSizeIterator<Item = FunctionParam<'_>>,
        _: Option<super::FunctionDefinitionContext>,
    ) -> CompiledFunction {
        unimplemented!()
    }
}
