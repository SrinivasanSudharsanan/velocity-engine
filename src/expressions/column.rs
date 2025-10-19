use crate::{Result, datatypes::SchemaRef};
use crate::expressions::{PhysicalExpr, ColumnarValue};
use arrow::{datatypes::DataType, record_batch::RecordBatch};

#[derive(Debug, Clone)]
pub struct Column {
    name: String,
    data_type: DataType,
    nullable: bool,  // ADD THIS FIELD
}

impl Column {
    pub fn new(name: String, data_type: DataType, nullable: bool) -> Self {
        Self { name, data_type, nullable }
    }
    
    // Helper to create from schema field
    pub fn from_field(field: &arrow::datatypes::Field) -> Self {
        Self {
            name: field.name().clone(),
            data_type: field.data_type().clone(),
            nullable: field.is_nullable(),
        }
    }
}

impl PhysicalExpr for Column {
    fn evaluate(&self, batch: &RecordBatch) -> Result<ColumnarValue> {
        let index = batch.schema().fields().iter().position(|f| f.name() == &self.name)
            .ok_or_else(|| crate::error::VelocityError::Internal(format!("Column '{}' not found", self.name)))?;
        
        Ok(ColumnarValue::Array(batch.column(index).clone()))
    }

    fn data_type(&self, _input_schema: &SchemaRef) -> Result<DataType> {
        Ok(self.data_type.clone())
    }

    fn to_string(&self) -> String {
        format!("Column({}, nullable: {})", self.name, self.nullable)
    }
}