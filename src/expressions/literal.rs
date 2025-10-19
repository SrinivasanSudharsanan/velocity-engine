use std::sync::Arc;
use crate::{Result, datatypes::SchemaRef};
use crate::expressions::{PhysicalExpr, ColumnarValue, ScalarValue};
use arrow::{datatypes::DataType, record_batch::RecordBatch, array::ArrayRef};

#[derive(Debug, Clone)]
pub struct Literal {
    value: ScalarValue,
    data_type: DataType,
}

impl Literal {
    pub fn new(value: ScalarValue) -> Self {
        let data_type = value.data_type();
        Self { value, data_type }
    }
}

impl PhysicalExpr for Literal {
    fn evaluate(&self, batch: &RecordBatch) -> Result<ColumnarValue> {
        let num_rows = batch.num_rows();
        let array: ArrayRef = match &self.value {
            ScalarValue::Boolean(Some(v)) => {
                let array = arrow::array::BooleanArray::from(vec![*v; num_rows]);
                Arc::new(array)
            }
            ScalarValue::Int32(Some(v)) => {
                let array = arrow::array::Int32Array::from(vec![*v; num_rows]);
                Arc::new(array)
            }
            ScalarValue::Int64(Some(v)) => {
                let array = arrow::array::Int64Array::from(vec![*v; num_rows]);
                Arc::new(array)
            }
            ScalarValue::Float64(Some(v)) => {
                let array = arrow::array::Float64Array::from(vec![*v; num_rows]);
                Arc::new(array)
            }
            ScalarValue::Utf8(Some(v)) => {
                let array = arrow::array::StringArray::from(vec![v.as_str(); num_rows]);
                Arc::new(array)
            }
            _ => return Err(crate::error::VelocityError::Internal("Null literals not supported".to_string())),
        };
        Ok(ColumnarValue::Array(array))
    }

    fn data_type(&self, _input_schema: &SchemaRef) -> Result<DataType> {
        Ok(self.data_type.clone())
    }

    fn to_string(&self) -> String {
        format!("Literal({:?})", self.value)
    }
}