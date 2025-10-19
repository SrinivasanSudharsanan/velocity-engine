use std::sync::Arc;
use regex::Regex;
use crate::{Result, datatypes::SchemaRef};
use crate::expressions::{PhysicalExpr, ColumnarValue, ScalarValue};
use arrow::{datatypes::DataType, record_batch::RecordBatch, array::*};

#[derive(Debug, Clone)]
pub struct LikeExpr {
    expr: Arc<dyn PhysicalExpr>,
    pattern: String,
    case_insensitive: bool,
    regex_pattern: Regex,
}

impl LikeExpr {
    pub fn new(expr: Arc<dyn PhysicalExpr>, pattern: String, case_insensitive: bool) -> Self {
        let regex_pattern = Self::like_to_regex(&pattern, case_insensitive);
        Self {
            expr,
            pattern,
            case_insensitive,  // This field is now USED!
            regex_pattern,
        }
    }

    fn like_to_regex(pattern: &str, case_insensitive: bool) -> Regex {
        let mut regex = String::new();
        regex.push('^');
        
        for ch in pattern.chars() {
            match ch {
                '%' => regex.push_str(".*"),
                '_' => regex.push('.'),
                '.' | '+' | '*' | '?' | '^' | '$' | '(' | ')' | '[' | ']' | '{' | '}' | '|' | '\\' => {
                    regex.push('\\');
                    regex.push(ch);
                }
                _ => regex.push(ch),
            }
        }
        regex.push('$');
        
        if case_insensitive {
            Regex::new(&format!("(?i){}", regex)).unwrap()
        } else {
            Regex::new(&regex).unwrap()
        }
    }
}
impl PhysicalExpr for LikeExpr {
    fn evaluate(&self, batch: &RecordBatch) -> Result<ColumnarValue> {
        let value = self.expr.evaluate(batch)?;
        
        match value {
            ColumnarValue::Array(array) => {
                let string_array = array.as_any().downcast_ref::<StringArray>()
                    .ok_or_else(|| crate::error::VelocityError::Internal("LIKE requires string array".to_string()))?;
                
                let mut builder = BooleanBuilder::new();
                for i in 0..string_array.len() {
                    if string_array.is_null(i) {
                        builder.append_null();
                    } else {
                        let value = string_array.value(i);
                        let matches = self.regex_pattern.is_match(value);
                        // builder.append_value(value);
                        builder.append_value(matches);
                    }
                }
                Ok(ColumnarValue::Array(Arc::new(builder.finish())))
            }
            ColumnarValue::Scalar(ScalarValue::Utf8(Some(value))) => {
                let matches = self.regex_pattern.is_match(&value);
                Ok(ColumnarValue::Scalar(ScalarValue::Boolean(Some(matches))))
            }
            _ => Err(crate::error::VelocityError::Internal(
                "LIKE requires string values".to_string()
            )),
        }
    }

    fn data_type(&self, _input_schema: &SchemaRef) -> Result<DataType> {
        Ok(DataType::Boolean)
    }

    fn children(&self) -> Vec<Arc<dyn PhysicalExpr>> {
        vec![Arc::clone(&self.expr)]
    }

    fn to_string(&self) -> String {
        format!("Like({} LIKE '{}')", self.expr.to_string(), self.pattern)
    }
}

#[derive(Debug, Clone)]
pub struct RegexExpr {
    expr: Arc<dyn PhysicalExpr>,
    pattern: String,
    regex: Regex,
}

impl RegexExpr {
    pub fn new(expr: Arc<dyn PhysicalExpr>, pattern: String) -> Self {
        let regex = Regex::new(&pattern).unwrap();
        Self { expr, pattern, regex }
    }
}

impl PhysicalExpr for RegexExpr {
    fn evaluate(&self, batch: &RecordBatch) -> Result<ColumnarValue> {
        let value = self.expr.evaluate(batch)?;
        
        match value {
            ColumnarValue::Array(array) => {
                let string_array = array.as_any().downcast_ref::<StringArray>()
                    .ok_or_else(|| crate::error::VelocityError::Internal("REGEX requires string array".to_string()))?;
                
                let mut builder = BooleanBuilder::new();
                for i in 0..string_array.len() {
                    if string_array.is_null(i) {
                        builder.append_null();
                    } else {
                        let value = string_array.value(i);
                        let matches = self.regex.is_match(value);
                        // builder.append_value(value);
                        builder.append_value(matches);
                    }
                }
                Ok(ColumnarValue::Array(Arc::new(builder.finish())))
            }
            ColumnarValue::Scalar(ScalarValue::Utf8(Some(value))) => {
                let matches = self.regex.is_match(&value);
                Ok(ColumnarValue::Scalar(ScalarValue::Boolean(Some(matches))))
            }
            _ => Err(crate::error::VelocityError::Internal(
                "REGEX requires string values".to_string()
            )),
        }
    }

    fn data_type(&self, _input_schema: &SchemaRef) -> Result<DataType> {
        Ok(DataType::Boolean)
    }

    fn children(&self) -> Vec<Arc<dyn PhysicalExpr>> {
        vec![Arc::clone(&self.expr)]
    }

    fn to_string(&self) -> String {
        format!("Regex({} ~ '{}')", self.expr.to_string(), self.pattern)
    }
}