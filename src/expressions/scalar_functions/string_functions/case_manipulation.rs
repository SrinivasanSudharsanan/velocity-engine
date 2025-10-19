use std::sync::Arc;
use arrow::datatypes::DataType;
use arrow::array::{Array, StringArray, StringBuilder};
use crate::{Result, expressions::{ColumnarValue, ScalarValue}};
use crate::expressions::scalar_functions::core::{ScalarFunction, FunctionCategory, utils};

#[derive(Debug)]
pub struct UpperFunction;

impl ScalarFunction for UpperFunction {
    fn name(&self) -> &str {
        "upper"
    }
    
    fn return_type(&self, input_types: &[DataType]) -> Result<DataType> {
        if input_types == [DataType::Utf8] {
            Ok(DataType::Utf8)
        } else {
            Err(crate::error::VelocityError::Execution(
                "UPPER requires a single string argument".to_string()
            ))
        }
    }
    
    fn category(&self) -> FunctionCategory {
        FunctionCategory::String
    }
    
    fn evaluate(&self, args: &[ColumnarValue]) -> Result<ColumnarValue> {
        if args.len() != 1 {
            return Err(crate::error::VelocityError::Execution(
                "UPPER requires exactly one argument".to_string()
            ));
        }
        
        let arg = &args[0];
        match arg {
            ColumnarValue::Array(array) => {
                let string_array = array.as_any().downcast_ref::<StringArray>()
                    .ok_or_else(|| crate::error::VelocityError::Internal(
                        "UPPER requires string array".to_string()
                    ))?;
                
                let mut builder = StringBuilder::new();
                for i in 0..string_array.len() {
                    if string_array.is_null(i) {
                        builder.append_null();
                    } else {
                        let upper = string_array.value(i).to_uppercase();
                        builder.append_value(upper);
                    }
                }
                Ok(ColumnarValue::Array(Arc::new(builder.finish())))
            }
            ColumnarValue::Scalar(ScalarValue::Utf8(Some(value))) => {
                let upper = value.to_uppercase();
                Ok(ColumnarValue::Scalar(ScalarValue::Utf8(Some(upper))))
            }
            ColumnarValue::Scalar(ScalarValue::Utf8(None)) => {
                Ok(ColumnarValue::Scalar(ScalarValue::Utf8(None)))
            }
            _ => Err(crate::error::VelocityError::Internal(
                "UPPER requires string values".to_string()
            )),
        }
    }
}

#[derive(Debug)]
pub struct LowerFunction;

impl ScalarFunction for LowerFunction {
    fn name(&self) -> &str {
        "lower"
    }
    
    fn return_type(&self, input_types: &[DataType]) -> Result<DataType> {
        if input_types == [DataType::Utf8] {
            Ok(DataType::Utf8)
        } else {
            Err(crate::error::VelocityError::Execution(
                "LOWER requires a single string argument".to_string()
            ))
        }
    }
    
    fn category(&self) -> FunctionCategory {
        FunctionCategory::String
    }
    
    fn evaluate(&self, args: &[ColumnarValue]) -> Result<ColumnarValue> {
        if args.len() != 1 {
            return Err(crate::error::VelocityError::Execution(
                "LOWER requires exactly one argument".to_string()
            ));
        }
        
        let arg = &args[0];
        match arg {
            ColumnarValue::Array(array) => {
                let string_array = array.as_any().downcast_ref::<StringArray>()
                    .ok_or_else(|| crate::error::VelocityError::Internal(
                        "LOWER requires string array".to_string()
                    ))?;
                
                let mut builder = StringBuilder::new();
                for i in 0..string_array.len() {
                    if string_array.is_null(i) {
                        builder.append_null();
                    } else {
                        let lower = string_array.value(i).to_lowercase();
                        builder.append_value(lower);
                    }
                }
                Ok(ColumnarValue::Array(Arc::new(builder.finish())))
            }
            ColumnarValue::Scalar(ScalarValue::Utf8(Some(value))) => {
                let lower = value.to_lowercase();
                Ok(ColumnarValue::Scalar(ScalarValue::Utf8(Some(lower))))
            }
            ColumnarValue::Scalar(ScalarValue::Utf8(None)) => {
                Ok(ColumnarValue::Scalar(ScalarValue::Utf8(None)))
            }
            _ => Err(crate::error::VelocityError::Internal(
                "LOWER requires string values".to_string()
            )),
        }
    }
}

#[derive(Debug)]
pub struct InitCapFunction;

impl ScalarFunction for InitCapFunction {
    fn name(&self) -> &str {
        "initcap"
    }
    
    fn return_type(&self, input_types: &[DataType]) -> Result<DataType> {
        if input_types == [DataType::Utf8] {
            Ok(DataType::Utf8)
        } else {
            Err(crate::error::VelocityError::Execution(
                "INITCAP requires a single string argument".to_string()
            ))
        }
    }
    
    fn category(&self) -> FunctionCategory {
        FunctionCategory::String
    }
    
    fn evaluate(&self, args: &[ColumnarValue]) -> Result<ColumnarValue> {
        if args.len() != 1 {
            return Err(crate::error::VelocityError::Execution(
                "INITCAP requires exactly one argument".to_string()
            ));
        }
        
        let arg = &args[0];
        match arg {
            ColumnarValue::Array(array) => {
                let string_array = array.as_any().downcast_ref::<StringArray>()
                    .ok_or_else(|| crate::error::VelocityError::Internal(
                        "INITCAP requires string array".to_string()
                    ))?;
                
                let mut builder = StringBuilder::new();
                for i in 0..string_array.len() {
                    if string_array.is_null(i) {
                        builder.append_null();
                    } else {
                        let initcapped = Self::initcap_string(string_array.value(i));
                        builder.append_value(initcapped);
                    }
                }
                Ok(ColumnarValue::Array(Arc::new(builder.finish())))
            }
            ColumnarValue::Scalar(ScalarValue::Utf8(Some(value))) => {
                let initcapped = Self::initcap_string(value);
                Ok(ColumnarValue::Scalar(ScalarValue::Utf8(Some(initcapped))))
            }
            ColumnarValue::Scalar(ScalarValue::Utf8(None)) => {
                Ok(ColumnarValue::Scalar(ScalarValue::Utf8(None)))
            }
            _ => Err(crate::error::VelocityError::Internal(
                "INITCAP requires string values".to_string()
            )),
        }
    }
}

impl InitCapFunction {
    fn initcap_string(s: &str) -> String {
        let mut result = String::with_capacity(s.len());
        let mut capitalize_next = true;
        
        for c in s.chars() {
            if c.is_whitespace() {
                capitalize_next = true;
                result.push(c);
            } else if capitalize_next {
                result.extend(c.to_uppercase());
                capitalize_next = false;
            } else {
                result.extend(c.to_lowercase());
            }
        }
        
        result
    }
}