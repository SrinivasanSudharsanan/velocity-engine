mod core;
mod registry;

pub use core::*;
pub use registry::*;

pub mod string_functions;
pub mod math_functions;
pub mod date_functions;
pub mod conditional_functions;

use std::sync::Arc;

pub fn create_default_registry() -> ScalarFunctionRegistry {
    let mut registry = ScalarFunctionRegistry::new();
    
    // Register string functions
    registry.register(Arc::new(string_functions::ConcatFunction));
    registry.register(Arc::new(string_functions::ConcatWsFunction));
    registry.register(Arc::new(string_functions::UpperFunction));
    registry.register(Arc::new(string_functions::LowerFunction));
    registry.register(Arc::new(string_functions::InitCapFunction));
    
    registry
}