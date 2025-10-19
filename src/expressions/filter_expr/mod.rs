pub mod in_notin;
pub mod between;
pub mod null_checks;
pub mod string_matches;
pub mod dynamic;
pub mod physical;
// pub mod column_comparison;  // ADD this

pub use in_notin::*;
pub use between::*;
pub use null_checks::*;
pub use string_matches::*;
pub use dynamic::*;
pub use physical::*;
// pub use column_comparison::*;  // ADD this




use std::sync::Arc;
use crate::{Result, datatypes::SchemaRef};
use crate::expressions::{PhysicalExpr, ScalarValue, Column};  // ADD ColumnComparisonExpr
use crate::expressions::comparision::column_comparison::ColumnComparisonExpr;
use crate::expressions::comparision::TypeCoercion;
use arrow::record_batch::RecordBatch;
use arrow::datatypes::DataType;

#[derive(Clone)]
pub enum FilterExpr {
    // IN / NOT IN operations
    In(String, Vec<ScalarValue>),
    NotIn(String, Vec<ScalarValue>),
    
    // NULL checks
    IsNull(String),
    IsNotNull(String),
    
    // String pattern matching
    Like(String, String),
    ILike(String, String),
    Regex(String, String),
    
    // Range checks
    Between(String, ScalarValue, ScalarValue),

    // Arithmetic comparisons
    ArithmeticEq(String, String),  // col1 + col2 = col3
    ArithmeticGt(String, String),  // col1 * 2 > col2
    
    // NEW: Column-to-column comparisons
    ColumnEq(String, String),      // col1 = col2
    ColumnNe(String, String),      // col1 != col2  
    ColumnGt(String, String),      // col1 > col2
    ColumnLt(String, String),      // col1 < col2
    ColumnGtEq(String, String),    // col1 >= col2
    ColumnLtEq(String, String),    // col1 <= col2
    
    // Dynamic predicates
    Dynamic(Arc<dyn Fn(&RecordBatch) -> Result<arrow::array::BooleanArray> + Send + Sync>),
}

impl std::fmt::Debug for FilterExpr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FilterExpr::In(col, values) => write!(f, "In({}, {:?})", col, values),
            FilterExpr::NotIn(col, values) => write!(f, "NotIn({}, {:?})", col, values),
            FilterExpr::IsNull(col) => write!(f, "IsNull({})", col),
            FilterExpr::IsNotNull(col) => write!(f, "IsNotNull({})", col),
            FilterExpr::Like(col, pattern) => write!(f, "Like({}, '{}')", col, pattern),
            FilterExpr::ILike(col, pattern) => write!(f, "ILike({}, '{}')", col, pattern),
            FilterExpr::Regex(col, pattern) => write!(f, "Regex({}, '{}')", col, pattern),
            FilterExpr::Between(col, lower, upper) => write!(f, "Between({}, {:?}, {:?})", col, lower, upper),

            FilterExpr::ColumnEq(left, right) => write!(f, "ColumnEq({}, {})", left, right),
            FilterExpr::ColumnNe(left, right) => write!(f, "ColumnNe({}, {})", left, right),
            FilterExpr::ColumnGt(left, right) => write!(f, "ColumnGt({}, {})", left, right),
            FilterExpr::ColumnLt(left, right) => write!(f, "ColumnLt({}, {})", left, right),
            FilterExpr::ColumnGtEq(left, right) => write!(f, "ColumnGtEq({}, {})", left, right),
            FilterExpr::ColumnLtEq(left, right) => write!(f, "ColumnLtEq({}, {})", left, right),
            FilterExpr::Dynamic(_) => write!(f, "DynamicFilter"),
            FilterExpr::ArithmeticEq(left, right) => write!(f, "ArithmeticEq({}, {})", left, right),
            FilterExpr::ArithmeticGt(left, right) => write!(f, "ArithmeticGt({}, {})", left, right),
        }
    }
}

impl FilterExpr {
    pub fn to_physical_expr(&self, input_schema: &SchemaRef) -> Result<Arc<dyn PhysicalExpr>> {
        let coercer = TypeCoercion::new();
        match self {
            // FilterExpr::In(col, values) => {
            //     let field = input_schema.field_with_name(col)?;
            //     let column_expr = Arc::new(Column::from_field(field));
            //     Ok(Arc::new(InExpr::new(column_expr, values.clone())))
            // }

            FilterExpr::In(col, values) => {
                let field = input_schema.field_with_name(col)?;
                let column_type = field.data_type();
                
                // Coerce all values to match column type
                let coerced_values: Vec<ScalarValue> = values.iter()
                    .map(|v| coercer.coerce_to_type(v.clone(), column_type))
                    .collect::<Result<_>>()?;
                
                let column_expr = Arc::new(Column::from_field(field));
                Ok(Arc::new(InExpr::new(column_expr, coerced_values)))
            }
            
            FilterExpr::NotIn(col, values) => {
                let field = input_schema.field_with_name(col)?;
                let column_expr = Arc::new(Column::from_field(field));
                Ok(Arc::new(NotInExpr::new(column_expr, values.clone())))
            }
            FilterExpr::IsNull(col) => {
                let field = input_schema.field_with_name(col)?;
                let column_expr = Arc::new(Column::from_field(field));
                Ok(Arc::new(IsNullExpr::new(column_expr)))
            }
            FilterExpr::IsNotNull(col) => {
                let field = input_schema.field_with_name(col)?;
                let column_expr = Arc::new(Column::from_field(field));
                Ok(Arc::new(IsNotNullExpr::new(column_expr)))
            }
            FilterExpr::Between(col, lower, upper) => {
                let field = input_schema.field_with_name(col)?;
                let column_expr = Arc::new(Column::from_field(field));
                Ok(Arc::new(BetweenExpr::new(column_expr, lower.clone(), upper.clone())))
            }
            FilterExpr::Like(col, pattern) => {
                let field = input_schema.field_with_name(col)?;
                if !matches!(field.data_type(), DataType::Utf8 | DataType::LargeUtf8) {
                    return Err(crate::error::VelocityError::Plan(
                        format!("LIKE operator requires string column, got {:?}", field.data_type())
                    ));
                }
                let column_expr = Arc::new(Column::from_field(field));
                Ok(Arc::new(LikeExpr::new(column_expr, pattern.clone(), false)))
            }
            FilterExpr::ILike(col, pattern) => {
                let field = input_schema.field_with_name(col)?;
                if !matches!(field.data_type(), DataType::Utf8 | DataType::LargeUtf8) {
                    return Err(crate::error::VelocityError::Plan(
                        format!("ILIKE operator requires string column, got {:?}", field.data_type())
                    ));
                }
                let column_expr = Arc::new(Column::from_field(field));
                Ok(Arc::new(LikeExpr::new(column_expr, pattern.clone(), true)))
            }
            FilterExpr::Regex(col, pattern) => {
                let field = input_schema.field_with_name(col)?;
                if !matches!(field.data_type(), DataType::Utf8 | DataType::LargeUtf8) {
                    return Err(crate::error::VelocityError::Plan(
                        format!("REGEX operator requires string column, got {:?}", field.data_type())
                    ));
                }
                let column_expr = Arc::new(Column::from_field(field));
                Ok(Arc::new(RegexExpr::new(column_expr, pattern.clone())))
            }
            FilterExpr::Dynamic(func) => {
                Ok(Arc::new(DynamicFilterExpr::new(Arc::clone(func))))
            }
            FilterExpr::ColumnEq(left_col, right_col) => {
                let left_expr = self.create_column_expr(left_col, input_schema)?;
                let right_expr = self.create_column_expr(right_col, input_schema)?;
                Ok(Arc::new(ColumnComparisonExpr::equals(left_expr, right_expr)))
            }
            FilterExpr::ColumnNe(left_col, right_col) => {
                let left_expr = self.create_column_expr(left_col, input_schema)?;
                let right_expr = self.create_column_expr(right_col, input_schema)?;
                Ok(Arc::new(ColumnComparisonExpr::not_equals(left_expr, right_expr)))
            }
            FilterExpr::ColumnGt(left_col, right_col) => {
                let left_expr = self.create_column_expr(left_col, input_schema)?;
                let right_expr = self.create_column_expr(right_col, input_schema)?;
                Ok(Arc::new(ColumnComparisonExpr::greater_than(left_expr, right_expr)))
            }
            FilterExpr::ColumnLt(left_col, right_col) => {
                let left_expr = self.create_column_expr(left_col, input_schema)?;
                let right_expr = self.create_column_expr(right_col, input_schema)?;
                Ok(Arc::new(ColumnComparisonExpr::less_than(left_expr, right_expr)))
            }
            FilterExpr::ColumnGtEq(left_col, right_col) => {
                let left_expr = self.create_column_expr(left_col, input_schema)?;
                let right_expr = self.create_column_expr(right_col, input_schema)?;
                Ok(Arc::new(ColumnComparisonExpr::greater_than_equal(left_expr, right_expr)))
            }
            FilterExpr::ColumnLtEq(left_col, right_col) => {
                let left_expr = self.create_column_expr(left_col, input_schema)?;
                let right_expr = self.create_column_expr(right_col, input_schema)?;
                Ok(Arc::new(ColumnComparisonExpr::less_than_equal(left_expr, right_expr)))
            }

            FilterExpr::ArithmeticEq(_, _) => {
                Err(crate::error::VelocityError::NotSupported(
                    "Arithmetic expressions not yet implemented".to_string()
                ))
            }
            FilterExpr::ArithmeticGt(_, _) => {
                Err(crate::error::VelocityError::NotSupported(
                    "Arithmetic expressions not yet implemented".to_string()
                ))
            }
        }
    }

    // CORRECTED: Move this helper function outside the match
    fn create_column_expr(&self, column_name: &str, schema: &SchemaRef) -> Result<Arc<dyn PhysicalExpr>> {
        let field = schema.field_with_name(column_name)?;
        Ok(Arc::new(Column::from_field(field)))
    }
}