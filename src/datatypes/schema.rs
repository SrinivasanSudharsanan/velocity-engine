use arrow::datatypes::Schema;
use std::sync::Arc;

pub type SchemaRef = Arc<Schema>;

#[derive(Debug, Clone)]
pub struct FieldSpec {
    pub name: String,
    pub data_type: arrow::datatypes::DataType,
    pub nullable: bool,
}

impl FieldSpec {
    pub fn new(name: String, data_type: arrow::datatypes::DataType, nullable: bool) -> Self {
        Self { name, data_type, nullable }
    }
    
    pub fn from_arrow_field(field: &arrow::datatypes::Field) -> Self {
        Self {
            name: field.name().clone(),
            data_type: field.data_type().clone(),
            nullable: field.is_nullable(),
        }
    }
}