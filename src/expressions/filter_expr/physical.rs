use std::sync::Arc;
use crate::{Result, datatypes::SchemaRef};
use crate::expressions::{PhysicalExpr, Column};
use arrow::datatypes::DataType;

/// Helper trait for filter expressions
pub trait FilterPhysicalExpr: PhysicalExpr {}

// Implement the trait for all filter expressions
impl FilterPhysicalExpr for super::in_notin::InExpr {}
impl FilterPhysicalExpr for super::in_notin::NotInExpr {}
impl FilterPhysicalExpr for super::between::BetweenExpr {}
impl FilterPhysicalExpr for super::null_checks::IsNullExpr {}
impl FilterPhysicalExpr for super::null_checks::IsNotNullExpr {}
impl FilterPhysicalExpr for super::string_matches::LikeExpr {}
impl FilterPhysicalExpr for super::string_matches::RegexExpr {}
impl FilterPhysicalExpr for super::dynamic::DynamicFilterExpr {}

/// Utility functions for working with filter expressions
pub struct FilterUtils;

impl FilterUtils {
    /// Create a column expression for filter operations
    pub fn create_column_expr(column_name: &str, schema: &SchemaRef) -> Result<Arc<dyn PhysicalExpr>> {
        let field = schema.field_with_name(column_name)
            .map_err(|_| crate::error::VelocityError::Execution(format!("Column '{}' not found", column_name)))?;
        
        Ok(Arc::new(Column::from_field(field)))
    }

    /// Validate that a predicate returns boolean type
    pub fn validate_predicate_type(predicate: &Arc<dyn PhysicalExpr>, schema: &SchemaRef) -> Result<()> {
        let predicate_type = predicate.data_type(schema)?;
        if predicate_type != DataType::Boolean {
            return Err(crate::error::VelocityError::Plan(format!(
                "Filter predicate must return boolean, got {:?}",
                predicate_type
            )));
        }
        Ok(())
    }
}