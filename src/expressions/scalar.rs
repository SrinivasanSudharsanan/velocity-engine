use arrow::array::*;
use std::sync::Arc;

// Your existing ScalarValue enum...
#[derive(Debug, Clone, PartialEq)]
pub enum ScalarValue {
    Boolean(Option<bool>),
    Int8(Option<i8>),
    Int16(Option<i16>),
    Int32(Option<i32>),
    Int64(Option<i64>),
    UInt8(Option<u8>),
    UInt16(Option<u16>),
    UInt32(Option<u32>),
    UInt64(Option<u64>),
    Float32(Option<f32>),
    Float64(Option<f64>),
    Utf8(Option<String>),
    LargeUtf8(Option<String>),
    // ... any other variants you have
}

impl ScalarValue {
    // Your existing data_type method...
    pub fn data_type(&self) -> arrow::datatypes::DataType {
        match self {
            ScalarValue::Boolean(_) => arrow::datatypes::DataType::Boolean,
            ScalarValue::Int8(_) => arrow::datatypes::DataType::Int8,
            ScalarValue::Int16(_) => arrow::datatypes::DataType::Int16,
            ScalarValue::Int32(_) => arrow::datatypes::DataType::Int32,
            ScalarValue::Int64(_) => arrow::datatypes::DataType::Int64,
            ScalarValue::UInt8(_) => arrow::datatypes::DataType::UInt8,
            ScalarValue::UInt16(_) => arrow::datatypes::DataType::UInt16,
            ScalarValue::UInt32(_) => arrow::datatypes::DataType::UInt32,
            ScalarValue::UInt64(_) => arrow::datatypes::DataType::UInt64,
            ScalarValue::Float32(_) => arrow::datatypes::DataType::Float32,
            ScalarValue::Float64(_) => arrow::datatypes::DataType::Float64,
            ScalarValue::Utf8(_) => arrow::datatypes::DataType::Utf8,
            ScalarValue::LargeUtf8(_) => arrow::datatypes::DataType::LargeUtf8,
        }
    }

    /// Convert a scalar value to an array of the specified size
    pub fn to_array_of_size(&self, size: usize) -> crate::Result<Arc<dyn Array>> {
        match self {
            ScalarValue::Boolean(v) => {
                let mut builder = BooleanBuilder::new();
                for _ in 0..size {
                    builder.append_option(*v);
                }
                Ok(Arc::new(builder.finish()))
            }
            ScalarValue::Int8(v) => {
                let mut builder = Int8Builder::new();
                for _ in 0..size {
                    builder.append_option(*v);
                }
                Ok(Arc::new(builder.finish()))
            }
            ScalarValue::Int16(v) => {
                let mut builder = Int16Builder::new();
                for _ in 0..size {
                    builder.append_option(*v);
                }
                Ok(Arc::new(builder.finish()))
            }
            ScalarValue::Int32(v) => {
                let mut builder = Int32Builder::new();
                for _ in 0..size {
                    builder.append_option(*v);
                }
                Ok(Arc::new(builder.finish()))
            }
            ScalarValue::Int64(v) => {
                let mut builder = Int64Builder::new();
                for _ in 0..size {
                    builder.append_option(*v);
                }
                Ok(Arc::new(builder.finish()))
            }
            ScalarValue::UInt8(v) => {
                let mut builder = UInt8Builder::new();
                for _ in 0..size {
                    builder.append_option(*v);
                }
                Ok(Arc::new(builder.finish()))
            }
            ScalarValue::UInt16(v) => {
                let mut builder = UInt16Builder::new();
                for _ in 0..size {
                    builder.append_option(*v);
                }
                Ok(Arc::new(builder.finish()))
            }
            ScalarValue::UInt32(v) => {
                let mut builder = UInt32Builder::new();
                for _ in 0..size {
                    builder.append_option(*v);
                }
                Ok(Arc::new(builder.finish()))
            }
            ScalarValue::UInt64(v) => {
                let mut builder = UInt64Builder::new();
                for _ in 0..size {
                    builder.append_option(*v);
                }
                Ok(Arc::new(builder.finish()))
            }
            ScalarValue::Float32(v) => {
                let mut builder = Float32Builder::new();
                for _ in 0..size {
                    builder.append_option(*v);
                }
                Ok(Arc::new(builder.finish()))
            }
            ScalarValue::Float64(v) => {
                let mut builder = Float64Builder::new();
                for _ in 0..size {
                    builder.append_option(*v);
                }
                Ok(Arc::new(builder.finish()))
            }
            ScalarValue::Utf8(v) => {
                let mut builder = StringBuilder::new();
                for _ in 0..size {
                    match v {
                        Some(s) => builder.append_value(s),
                        None => builder.append_null(),
                    }
                }
                Ok(Arc::new(builder.finish()))
            }
            ScalarValue::LargeUtf8(v) => {
                let mut builder = LargeStringBuilder::new();
                for _ in 0..size {
                    match v {
                        Some(s) => builder.append_value(s),
                        None => builder.append_null(),
                    }
                }
                Ok(Arc::new(builder.finish()))
            }
        }
    }
}