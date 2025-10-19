pub mod column;
pub mod literal;
pub mod binary;
pub mod filter_expr;
pub mod aggregate_expr;
pub mod cast;
pub mod comparision;
pub mod logical;
pub mod scalar;
pub mod scalar_functions;
pub use scalar_functions::*;
pub use column::*;
pub use literal::*;
pub use binary::*;
pub use filter_expr::*;
pub use comparision::{ColumnComparisonExpr, ArithmeticExpr, ArithmeticOperator};
// pub use aggregate_expr::*;
// pub use cast::*;
// pub use comparison::*;
pub use logical::*;

pub use scalar_functions::{
    ScalarFunction, ScalarFunctionExpr, FunctionCategory,
    ScalarFunctionRegistry, create_default_registry,
};

use crate::{Result, datatypes::SchemaRef};
use arrow::{datatypes::DataType, record_batch::RecordBatch, array::ArrayRef};

pub trait PhysicalExpr: Send + Sync + std::fmt::Debug {
    fn evaluate(&self, batch: &RecordBatch) -> Result<ColumnarValue>;
    fn data_type(&self, input_schema: &SchemaRef) -> Result<DataType>;
    fn children(&self) -> Vec<std::sync::Arc<dyn PhysicalExpr>> {
        vec![]
    }
    fn to_string(&self) -> String;
}

#[derive(Debug, Clone)]
pub enum ColumnarValue {
    Array(ArrayRef),
    Scalar(ScalarValue),
}

// #[derive(Debug, Clone, PartialEq, Eq, Hash)]
// pub enum ScalarValue {
//     Boolean(Option<bool>),
//     Int8(Option<i8>),
//     Int16(Option<i16>),
//     Int32(Option<i32>),
//     Int64(Option<i64>),
//     UInt8(Option<u8>),
//     UInt16(Option<u16>),
//     UInt32(Option<u32>),
//     UInt64(Option<u64>),
//     // Float32(Option<f32>),
//     // Float64(Option<f64>),
//     Utf8(Option<String>),
//     LargeUtf8(Option<String>),
// }

// pub enum ScalarValue {
//     Boolean(Option<bool>),
//     Int8(Option<i8>),
//     Int16(Option<i16>),
//     Int32(Option<i32>),
//     Int64(Option<i64>),
//     UInt8(Option<u8>),
//     UInt16(Option<u16>),
//     UInt32(Option<u32>),
//     UInt64(Option<u64>),
//     Float32(Option<f32>),    // ADD THIS
//     Float64(Option<f64>),    // ADD THIS
//     Utf8(Option<String>),
//     LargeUtf8(Option<String>),
// }
#[derive(Debug, Clone, PartialEq)]  // REMOVED: Eq, Hash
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
    Date32(Option<i32>),  // days since UNIX epoch
    Date64(Option<i64>),  // milliseconds since UNIX epoch
}

impl ScalarValue {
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
            ScalarValue::Date32(_) => DataType::Date32,
            ScalarValue::Date64(_) => DataType::Date64,
        }
    }
}