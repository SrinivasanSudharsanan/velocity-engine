pub mod filter;
pub mod project;
pub mod aggregate;
pub mod scan;

pub use filter::*;
// Remove unused re-exports since they're not implemented yet
// pub use project::*;
// pub use aggregate::*; 
// pub use scan::*;

use crate::execution_plan::ExecutionPlan;

/// Common trait for all operators
pub trait Operator: ExecutionPlan {
    fn name(&self) -> &str;
}