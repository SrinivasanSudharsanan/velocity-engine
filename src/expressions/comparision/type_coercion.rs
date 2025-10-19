use crate::{Result, expressions::ScalarValue};
use arrow::datatypes::DataType;

#[derive(Debug, Clone)]
pub struct TypeCoercion {
    // Configuration for coercion rules
    allow_string_to_numeric: bool,
    allow_numeric_to_string: bool,
    allow_date_conversions: bool,
    strict_mode: bool,
}

impl Default for TypeCoercion {
    fn default() -> Self {
        Self {
            allow_string_to_numeric: true,
            allow_numeric_to_string: true, 
            allow_date_conversions: true,
            strict_mode: false,
        }
    }
}

impl TypeCoercion {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn new_strict() -> Self {
        Self {
            allow_string_to_numeric: false,  // No auto-conversion
            allow_numeric_to_string: false,  // No auto-conversion  
            allow_date_conversions: false,   // No auto-conversion
            strict_mode: true,               // Strict SQL compliance
        }
    }

    pub fn new_liberal() -> Self {
        Self::default()  // All conversions allowed
    }

    /// Coerce with strict mode checking
    pub fn coerce_to_type(&self, value: ScalarValue, target_type: &DataType) -> Result<ScalarValue> {
        if self.strict_mode {
            self.coerce_strict(value, target_type)
        } else {
            self.coerce_liberal(value, target_type)
        }
    }

    fn coerce_strict(&self, value: ScalarValue, target_type: &DataType) -> Result<ScalarValue> {
        match (&value, target_type) {
            // Only allow safe widening conversions in strict mode
            (ScalarValue::Int32(Some(n)), DataType::Int64) => {
                Ok(ScalarValue::Int64(Some(*n as i64)))
            }
            (ScalarValue::Int32(Some(n)), DataType::Float64) => {
                Ok(ScalarValue::Float64(Some(*n as f64)))
            }
            (ScalarValue::Int64(Some(n)), DataType::Float64) => {
                Ok(ScalarValue::Float64(Some(*n as f64)))
            }
            
            // Reject string<->numeric conversions in strict mode
            (ScalarValue::Utf8(Some(_)), DataType::Int32) 
            | (ScalarValue::Utf8(Some(_)), DataType::Int64)
            | (ScalarValue::Utf8(Some(_)), DataType::Float64)
            | (ScalarValue::Int32(Some(_)), DataType::Utf8)
            | (ScalarValue::Int64(Some(_)), DataType::Utf8)
            | (ScalarValue::Float64(Some(_)), DataType::Utf8) => {
                Err(crate::error::VelocityError::Execution(
                    format!("Strict mode: cannot convert {:?} to {:?}", 
                           value.data_type(), target_type)
                ))
            }
            
            // Reject date conversions in strict mode
            (ScalarValue::Utf8(Some(_)), DataType::Date32)
            | (ScalarValue::Utf8(Some(_)), DataType::Date64) => {
                Err(crate::error::VelocityError::Execution(
                    format!("Strict mode: cannot convert string to date: {}", 
                           value.data_type())
                ))
            }
            
            // Same type or NULL - always allowed
            _ if value.data_type() == *target_type => Ok(value),
            (ScalarValue::Utf8(None), _) => Ok(ScalarValue::Utf8(None)),
            (ScalarValue::Int32(None), _) => Ok(ScalarValue::Int32(None)),
            (ScalarValue::Int64(None), _) => Ok(ScalarValue::Int64(None)),
            (ScalarValue::Float64(None), _) => Ok(ScalarValue::Float64(None)),
            (ScalarValue::Date32(None), _) => Ok(ScalarValue::Date32(None)),
            (ScalarValue::Date64(None), _) => Ok(ScalarValue::Date64(None)),
            
            // Unsupported in strict mode
            _ => Err(crate::error::VelocityError::Execution(
                format!("Strict mode: cannot convert {:?} to {:?}", 
                       value.data_type(), target_type)
            )),
        }
    }

    fn coerce_liberal(&self, value: ScalarValue, target_type: &DataType) -> Result<ScalarValue> {
        match (&value, target_type) {
            // Same type - no coercion needed
            (_, target) if value.data_type() == *target => Ok(value),
            
            // String to Numeric conversions
            (ScalarValue::Utf8(Some(s)), DataType::Int32) if self.allow_string_to_numeric => {
                s.parse::<i32>()
                    .map(|n| ScalarValue::Int32(Some(n)))
                    .map_err(|_| crate::error::VelocityError::Execution(
                        format!("Cannot convert string '{}' to Int32", s)
                    ))
            }
            (ScalarValue::Utf8(Some(s)), DataType::Int64) if self.allow_string_to_numeric => {
                s.parse::<i64>()
                    .map(|n| ScalarValue::Int64(Some(n)))
                    .map_err(|_| crate::error::VelocityError::Execution(
                        format!("Cannot convert string '{}' to Int64", s)
                    ))
            }
            (ScalarValue::Utf8(Some(s)), DataType::Float64) if self.allow_string_to_numeric => {
                s.parse::<f64>()
                    .map(|n| ScalarValue::Float64(Some(n)))
                    .map_err(|_| crate::error::VelocityError::Execution(
                        format!("Cannot convert string '{}' to Float64", s)
                    ))
            }
            
            // Numeric to String conversions
            (ScalarValue::Int32(Some(n)), DataType::Utf8) if self.allow_numeric_to_string => {
                Ok(ScalarValue::Utf8(Some(n.to_string())))
            }
            (ScalarValue::Int64(Some(n)), DataType::Utf8) if self.allow_numeric_to_string => {
                Ok(ScalarValue::Utf8(Some(n.to_string())))
            }
            (ScalarValue::Float64(Some(n)), DataType::Utf8) if self.allow_numeric_to_string => {
                Ok(ScalarValue::Utf8(Some(n.to_string())))
            }
            
            // Numeric widening conversions (safe)
            (ScalarValue::Int32(Some(n)), DataType::Int64) => {
                Ok(ScalarValue::Int64(Some(*n as i64)))
            }
            (ScalarValue::Int32(Some(n)), DataType::Float64) => {
                Ok(ScalarValue::Float64(Some(*n as f64)))
            }
            (ScalarValue::Int64(Some(n)), DataType::Float64) => {
                Ok(ScalarValue::Float64(Some(*n as f64)))
            }
            
            // Date conversions
            (ScalarValue::Utf8(Some(s)), DataType::Date32) if self.allow_date_conversions => {
                self.parse_date_string(s)
                    .map(|days| ScalarValue::Date32(Some(days)))
            }
            (ScalarValue::Utf8(Some(s)), DataType::Date64) if self.allow_date_conversions => {
                self.parse_date_string(s)
                    .map(|days| ScalarValue::Date64(Some(days as i64 * 86400000)))
            }
            
            // NULL handling - preserve NULL
            (ScalarValue::Utf8(None), _) => Ok(ScalarValue::Utf8(None)),
            (ScalarValue::Int32(None), _) => Ok(ScalarValue::Int32(None)),
            (ScalarValue::Int64(None), _) => Ok(ScalarValue::Int64(None)),
            (ScalarValue::Float64(None), _) => Ok(ScalarValue::Float64(None)),
            (ScalarValue::Date32(None), _) => Ok(ScalarValue::Date32(None)),
            (ScalarValue::Date64(None), _) => Ok(ScalarValue::Date64(None)),

            // Unsupported conversion
            _ => Err(crate::error::VelocityError::NotSupported(
                format!("Cannot coerce {:?} to {:?}", value.data_type(), target_type)
            )),
        }
    }

    /// Coerce two values to compatible types for comparison
    pub fn coerce_pair(&self, left: ScalarValue, right: ScalarValue) -> Result<(ScalarValue, ScalarValue)> {
        let left_type = left.data_type();
        let right_type = right.data_type();
        
        // Same type - no coercion needed
        if left_type == right_type {
            return Ok((left, right));
        }
        
        // Prefer numeric types when possible
        if self.is_numeric(&left_type) && self.is_numeric(&right_type) {
            // Coerce to the wider numeric type
            let target_type = self.wider_numeric_type(&left_type, &right_type);
            let coerced_left = self.coerce_to_type(left, &target_type)?;
            let coerced_right = self.coerce_to_type(right, &target_type)?;
            return Ok((coerced_left, coerced_right));
        }
        
        // String <-> Numeric conversions
        if self.is_string(&left_type) && self.is_numeric(&right_type) && self.allow_string_to_numeric {
            let coerced_left = self.coerce_to_type(left, &right_type)?;
            return Ok((coerced_left, right));
        }
        if self.is_numeric(&left_type) && self.is_string(&right_type) && self.allow_numeric_to_string {
            let coerced_right = self.coerce_to_type(right, &left_type)?;
            return Ok((left, coerced_right));
        }
        
        Err(crate::error::VelocityError::NotSupported(
            format!("Cannot coerce incompatible types: {:?} and {:?}", left_type, right_type)
        ))
    }
    
    // Helper methods
    fn is_numeric(&self, data_type: &DataType) -> bool {
        matches!(data_type,
            DataType::Int8 | DataType::Int16 | DataType::Int32 | DataType::Int64 |
            DataType::UInt8 | DataType::UInt16 | DataType::UInt32 | DataType::UInt64 |
            DataType::Float32 | DataType::Float64
        )
    }
    
    fn is_string(&self, data_type: &DataType) -> bool {
        matches!(data_type, DataType::Utf8 | DataType::LargeUtf8)
    }
    
    fn wider_numeric_type(&self, t1: &DataType, t2: &DataType) -> DataType {
        // Simple widening rules: Float64 > Int64 > Int32
        if matches!(t1, DataType::Float64) || matches!(t2, DataType::Float64) {
            DataType::Float64
        } else if matches!(t1, DataType::Int64) || matches!(t2, DataType::Int64) {
            DataType::Int64
        } else {
            DataType::Int32
        }
    }

    fn parse_date_string(&self, date_str: &str) -> Result<i32> {
        // Simple date parser - can enhance later
        let parts: Vec<&str> = date_str.split('-').collect();
        if parts.len() == 3 {
            let year = parts[0].parse::<i32>()
                .map_err(|_| crate::error::VelocityError::Execution("Invalid year".to_string()))?;
            let month = parts[1].parse::<u32>()
                .map_err(|_| crate::error::VelocityError::Execution("Invalid month".to_string()))?;
            let day = parts[2].parse::<u32>()
                .map_err(|_| crate::error::VelocityError::Execution("Invalid day".to_string()))?;
            
            // Fixed: Convert everything to i32 before arithmetic
            let days = (year - 1970) * 365 
                + (month as i32 - 1) * 30 
                + (day as i32 - 1);
            Ok(days)
        } else {
            Err(crate::error::VelocityError::Execution(
                format!("Invalid date format: {}, expected YYYY-MM-DD", date_str)
            ))
        }
    }
}