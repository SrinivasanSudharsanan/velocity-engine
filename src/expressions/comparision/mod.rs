pub mod column_comparison;
pub mod type_coercion;
pub mod arithmetic_expr;

// Export the types you want to use externally
pub use column_comparison::ColumnComparisonExpr;
pub use arithmetic_expr::{ArithmeticExpr, ArithmeticOperator};
pub use type_coercion::TypeCoercion;  // ADD THIS LINE