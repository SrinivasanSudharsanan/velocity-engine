use std::collections::HashMap;
use std::sync::Arc;
use arrow::datatypes::DataType;
use super::core::ScalarFunction;  // Remove unused imports

pub struct ScalarFunctionRegistry {
    functions: HashMap<String, Vec<Arc<dyn ScalarFunction>>>,
}

impl ScalarFunctionRegistry {
    pub fn new() -> Self {
        Self {
            functions: HashMap::new(),
        }
    }
    
    pub fn register(&mut self, function: Arc<dyn ScalarFunction>) {
        let name = function.name().to_lowercase();
        self.functions.entry(name).or_insert_with(Vec::new).push(function);
    }
    
    pub fn find_function(&self, name: &str, arg_types: &[DataType]) -> Option<Arc<dyn ScalarFunction>> {
        let name = name.to_lowercase();
        self.functions.get(&name).and_then(|funcs| {
            funcs.iter().find(|func| {
                match func.return_type(arg_types) {
                    Ok(_) => true,
                    Err(_) => false,
                }
            }).cloned()
        })
    }
    
    pub fn get_function_names(&self) -> Vec<&str> {
        self.functions.keys().map(|s| s.as_str()).collect()
    }
}

impl Default for ScalarFunctionRegistry {
    fn default() -> Self {
        Self::new()
    }
}