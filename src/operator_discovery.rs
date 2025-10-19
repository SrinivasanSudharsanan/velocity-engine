// src/operator_discovery.rs
use datafusion::physical_plan::ExecutionPlan;
use std::any::Any;

/// Discover and analyze all operators in a physical plan
pub struct OperatorAnalyzer;

impl OperatorAnalyzer {
    /// Analyze a physical plan and return detailed operator information
    pub fn analyze_plan(&self, plan: &dyn ExecutionPlan) -> PlanAnalysis {
        let mut operators = Vec::new();
        self.collect_operators(plan, 0, &mut operators);
        
        PlanAnalysis {
            operators: operators.clone(),
            total_operators: operators.len(),
            has_simd_opportunities: operators.iter().any(|op| op.simd_opportunity),
            has_streaming_opportunities: operators.iter().any(|op| op.streaming_opportunity),
        }
    }
    
    fn collect_operators(&self, plan: &dyn ExecutionPlan, depth: usize, operators: &mut Vec<OperatorInfo>) {
        let operator_name = Self::get_operator_name(plan);
        let info = OperatorInfo {
            name: operator_name.clone(),
            depth,
            simd_opportunity: Self::has_simd_opportunity(&operator_name),
            streaming_opportunity: Self::has_streaming_opportunity(&operator_name),
            description: Self::get_operator_description(&operator_name),
            children_count: plan.children().len(),
        };
        
        operators.push(info);
        
        // Recursively analyze children
        for child in plan.children() {
            self.collect_operators(child.as_ref(), depth + 1, operators);
        }
    }
    
    fn get_operator_name(plan: &dyn ExecutionPlan) -> String {
        // Try to downcast to specific operator types
        if plan.as_any().is::<datafusion::physical_plan::projection::ProjectionExec>() {
            return "ProjectionExec".to_string();
        }
        if plan.as_any().is::<datafusion::physical_plan::filter::FilterExec>() {
            return "FilterExec".to_string();
        }
        if plan.as_any().is::<datafusion::physical_plan::aggregates::AggregateExec>() {
            return "HashAggregateExec".to_string();
        }
        if plan.as_any().is::<datafusion::physical_plan::sorts::sort::SortExec>() {
            return "SortExec".to_string();
        }
        if plan.as_any().is::<datafusion::physical_plan::joins::HashJoinExec>() {
            return "HashJoinExec".to_string();
        }
        if plan.as_any().is::<datafusion::physical_plan::windows::WindowAggExec>() {
            return "WindowAggExec".to_string();
        }
        if plan.as_any().is::<datafusion::physical_plan::limit::GlobalLimitExec>() {
            return "GlobalLimitExec".to_string();
        }
        if plan.as_any().is::<datafusion::physical_plan::limit::LocalLimitExec>() {
            return "LocalLimitExec".to_string();
        }
        if plan.as_any().is::<datafusion::physical_plan::union::UnionExec>() {
            return "UnionExec".to_string();
        }
        if plan.as_any().is::<datafusion::physical_plan::coalesce_batches::CoalesceBatchesExec>() {
            return "CoalesceBatchesExec".to_string();
        }
        if plan.as_any().is::<datafusion::physical_plan::coalesce_partitions::CoalescePartitionsExec>() {
            return "CoalescePartitionsExec".to_string();
        }
        if plan.as_any().is::<datafusion::physical_plan::repartition::RepartitionExec>() {
            return "RepartitionExec".to_string();
        }
        if plan.as_any().is::<datafusion::physical_plan::empty::EmptyExec>() {
            return "EmptyExec".to_string();
        }
        if plan.as_any().is::<datafusion::physical_plan::expressions::PhysicalSortExpr>() {
            return "PhysicalSortExpr".to_string();
        }
        
        // Fallback: try to get type name
        let type_name = std::any::type_name_of_val(plan);
        let short_name = type_name
            .split("::")
            .last()
            .unwrap_or("UnknownOperator");
            
        // Clean up common patterns
        match short_name {
            "ProjectionExec" => "ProjectionExec".to_string(),
            "FilterExec" => "FilterExec".to_string(), 
            "AggregateExec" => "HashAggregateExec".to_string(),
            "SortExec" => "SortExec".to_string(),
            "HashJoinExec" => "HashJoinExec".to_string(),
            "WindowAggExec" => "WindowAggExec".to_string(),
            "UnionExec" => "UnionExec".to_string(),
            "LimitExec" => "LimitExec".to_string(),
            "MemoryExec" => "MemoryExec".to_string(),
            _ => short_name.to_string(),
        }
    }
    
    fn has_simd_opportunity(operator_name: &str) -> bool {
        matches!(
            operator_name,
            "FilterExec" | "ProjectionExec" | "HashAggregateExec" | "HashJoinExec" | "SortExec"
        )
    }
    
    fn has_streaming_opportunity(operator_name: &str) -> bool {
        matches!(
            operator_name,
            "HashAggregateExec" | "WindowAggExec" | "SortExec" | "HashJoinExec"
        )
    }
    
    fn get_operator_description(operator_name: &str) -> String {
        match operator_name {
            "ProjectionExec" => "Selects specific columns (SELECT a, b, c)".to_string(),
            "FilterExec" => "Filters rows based on condition (WHERE clause)".to_string(),
            "HashAggregateExec" => "Group by and aggregations using hash tables".to_string(),
            "SortExec" => "Sorts data (ORDER BY)".to_string(),
            "HashJoinExec" => "Joins tables using hash tables".to_string(),
            "CrossJoinExec" => "Cartesian product joins".to_string(),
            "WindowAggExec" => "Window functions (ROW_NUMBER, RANK, etc.)".to_string(),
            "UnionExec" => "Combines multiple inputs (UNION ALL)".to_string(),
            "GlobalLimitExec" => "Global row limit (LIMIT)".to_string(),
            "LocalLimitExec" => "Per-partition row limit".to_string(),
            "CoalesceBatchesExec" => "Combines small batches into larger ones".to_string(),
            "CoalescePartitionsExec" => "Combines partitions".to_string(),
            "RepartitionExec" => "Changes data distribution across partitions".to_string(),
            "EmptyExec" => "Empty data source".to_string(),
            "PhysicalSortExpr" => "Sort expression".to_string(),
            "MemoryExec" => "Reads in-memory data".to_string(),
            _ => format!("Operator: {}", operator_name),
        }
    }
    
    /// Print a summary of all known DataFusion operators
    pub fn print_operator_catalog() {
        println!("=== DataFusion Physical Operators Catalog ===");
        
        let operators = vec![
            ("ProjectionExec", "Column selection", "HIGH", "LOW"),
            ("FilterExec", "Row filtering", "HIGH", "LOW"),
            ("HashAggregateExec", "Group by aggregations", "HIGH", "HIGH"),
            ("SortExec", "Data sorting", "MEDIUM", "HIGH"),
            ("HashJoinExec", "Hash-based joins", "HIGH", "MEDIUM"),
            ("WindowAggExec", "Window functions", "MEDIUM", "HIGH"),
            ("UnionExec", "Combine multiple inputs", "LOW", "LOW"),
            ("GlobalLimitExec", "Global row limit", "LOW", "LOW"),
            ("LocalLimitExec", "Per-partition limit", "LOW", "LOW"),
            ("CoalesceBatchesExec", "Batch optimization", "LOW", "LOW"),
            ("CoalescePartitionsExec", "Partition optimization", "LOW", "LOW"),
            ("RepartitionExec", "Data redistribution", "LOW", "LOW"),
            ("EmptyExec", "Empty data source", "LOW", "LOW"),
            ("MemoryExec", "In-memory source", "LOW", "LOW"),
        ];
        
        println!("\n{:<25} {:<30} {:<10} {:<10}", "Operator", "Description", "SIMD Potential", "Streaming Potential");
        println!("{:-<25} {:-<30} {:-<10} {:-<10}", "", "", "", "");
        
        for (name, desc, simd, streaming) in operators {
            println!("{:<25} {:<30} {:<10} {:<10}", name, desc, simd, streaming);
        }
        
        println!("\n🎯 **Priority Targets for Velocity:**");
        println!("  1. FilterExec + ProjectionExec (Easy SIMD wins)");
        println!("  2. HashAggregateExec (SIMD + Streaming state)");
        println!("  3. WindowAggExec (Streaming state)");
        println!("  4. HashJoinExec (Complex but high impact)");
    }
}

#[derive(Debug, Clone)]
pub struct OperatorInfo {
    pub name: String,
    pub depth: usize,
    pub simd_opportunity: bool,
    pub streaming_opportunity: bool,
    pub description: String,
    pub children_count: usize,
}

#[derive(Debug)]
pub struct PlanAnalysis {
    pub operators: Vec<OperatorInfo>,
    pub total_operators: usize,
    pub has_simd_opportunities: bool,
    pub has_streaming_opportunities: bool,
}

impl PlanAnalysis {
    pub fn print_summary(&self) {
        println!("\n📊 Plan Analysis Summary:");
        println!("  Total operators: {}", self.total_operators);
        println!("  SIMD opportunities: {}", self.has_simd_opportunities);
        println!("  Streaming opportunities: {}", self.has_streaming_opportunities);
        
        if self.operators.is_empty() {
            println!("\n❌ No operators detected - may need manual inspection");
            return;
        }
        
        println!("\n🔍 Operator Details:");
        for op in &self.operators {
            let indent = "  ".repeat(op.depth);
            let simd_indicator = if op.simd_opportunity { "🚀" } else { "  " };
            let streaming_indicator = if op.streaming_opportunity { "🌊" } else { "  " };
            
            println!("{}{} {} {} - {}", indent, simd_indicator, streaming_indicator, op.name, op.description);
        }
    }
}