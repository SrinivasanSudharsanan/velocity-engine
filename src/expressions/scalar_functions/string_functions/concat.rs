use std::sync::Arc;
use arrow::datatypes::DataType;
use arrow::array::{Array, StringArray, StringBuilder};
use crate::{Result, expressions::{ColumnarValue, ScalarValue}};
use crate::expressions::scalar_functions::core::{ScalarFunction, FunctionCategory};

#[derive(Debug)]
pub struct ConcatFunction;

impl ScalarFunction for ConcatFunction {
    fn name(&self) -> &str {
        "concat"
    }
    
    fn return_type(&self, input_types: &[DataType]) -> Result<DataType> {
        if input_types.iter().all(|t| matches!(t, DataType::Utf8)) {
            Ok(DataType::Utf8)
        } else {
            Err(crate::error::VelocityError::Execution(
                "CONCAT requires all string arguments".to_string()
            ))
        }
    }
    
    fn category(&self) -> FunctionCategory {
        FunctionCategory::String
    }
    
    fn evaluate(&self, args: &[ColumnarValue]) -> Result<ColumnarValue> {
        if args.is_empty() {
            return Ok(ColumnarValue::Scalar(ScalarValue::Utf8(Some(String::new()))));
        }
        
        // For now, only handle cases where all args are arrays OR all args are scalars
        let all_arrays = args.iter().all(|arg| matches!(arg, ColumnarValue::Array(_)));
        let all_scalars = args.iter().all(|arg| matches!(arg, ColumnarValue::Scalar(_)));
        
        if all_arrays {
            self.evaluate_arrays(args)
        } else if all_scalars {
            self.evaluate_scalars(args)
        } else {
            // Mixed case not supported until we have proper scalar-to-array conversion
            Err(crate::error::VelocityError::NotSupported(
                "Mixed array/scalar arguments not yet supported for CONCAT".to_string()
            ))
        }
    }
}

impl ConcatFunction {
    fn evaluate_arrays(&self, args: &[ColumnarValue]) -> Result<ColumnarValue> {
        let string_arrays: Vec<&StringArray> = args.iter()
            .map(|arg| match arg {
                ColumnarValue::Array(array) => array.as_any().downcast_ref::<StringArray>()
                    .ok_or_else(|| crate::error::VelocityError::Internal(
                        "CONCAT requires string arrays".to_string()
                    )),
                _ => Err(crate::error::VelocityError::Internal(
                    "Expected array argument".to_string()
                )),
            })
            .collect::<Result<Vec<_>>>()?;
        
        let array_len = string_arrays[0].len();
        let mut builder = StringBuilder::new();
        
        for i in 0..array_len {
            if string_arrays.iter().any(|arr| arr.is_null(i)) {
                builder.append_null();
            } else {
                let concatenated = string_arrays.iter()
                    .map(|arr| arr.value(i))
                    .collect::<String>();
                builder.append_value(concatenated);
            }
        }
        
        Ok(ColumnarValue::Array(Arc::new(builder.finish())))
    }
    
    fn evaluate_scalars(&self, args: &[ColumnarValue]) -> Result<ColumnarValue> {
        let parts: Vec<String> = args.iter()
            .map(|arg| match arg {
                ColumnarValue::Scalar(ScalarValue::Utf8(Some(s))) => Ok(s.clone()),
                ColumnarValue::Scalar(ScalarValue::Utf8(None)) => Ok(String::new()), // Treat NULL as empty string
                _ => Err(crate::error::VelocityError::Internal(
                    "CONCAT requires string scalars".to_string()
                )),
            })
            .collect::<Result<Vec<_>>>()?;
        
        let result = parts.join("");
        Ok(ColumnarValue::Scalar(ScalarValue::Utf8(Some(result))))
    }
}

#[derive(Debug)]
pub struct ConcatWsFunction;

impl ScalarFunction for ConcatWsFunction {
    fn name(&self) -> &str {
        "concat_ws"
    }
    
    fn return_type(&self, input_types: &[DataType]) -> Result<DataType> {
        if input_types.len() >= 2 && input_types.iter().all(|t| matches!(t, DataType::Utf8)) {
            Ok(DataType::Utf8)
        } else {
            Err(crate::error::VelocityError::Execution(
                "CONCAT_WS requires separator and at least one string argument".to_string()
            ))
        }
    }
    
    fn category(&self) -> FunctionCategory {
        FunctionCategory::String
    }
    
    fn evaluate(&self, args: &[ColumnarValue]) -> Result<ColumnarValue> {
        if args.len() < 2 {
            return Err(crate::error::VelocityError::Execution(
                "CONCAT_WS requires at least 2 arguments".to_string()
            ));
        }
        
        let _separator = match &args[0] {
            ColumnarValue::Scalar(ScalarValue::Utf8(Some(sep))) => sep.clone(),
            ColumnarValue::Scalar(ScalarValue::Utf8(None)) => String::new(),
            _ => return Err(crate::error::VelocityError::Internal(
                "CONCAT_WS separator must be a string".to_string()
            )),
        };
        
        let string_args = &args[1..];
        
        // For now, use regular CONCAT logic (we'll enhance with separator later)
        ConcatFunction.evaluate(string_args)
    }
}