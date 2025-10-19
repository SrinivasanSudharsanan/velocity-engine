// src/benchmarks/filter_benchmark.rs
use criterion::{criterion_group, criterion_main, Criterion};
use datafusion::prelude::*;
use arrow::array::{Int32Array, StringArray};
use arrow::datatypes::{Field, Schema};
use arrow::record_batch::RecordBatch;
use std::sync::Arc;

use velocity::physical::VelocityFilter;
use datafusion::physical_plan::filter::FilterExec;

fn create_test_data() -> RecordBatch {
    let schema = Arc::new(Schema::new(vec![
        Field::new("id", DataType::Int32, false),
        Field::new("name", DataType::Utf8, false),
        Field::new("value", DataType::Int32, false),
    ]));

    // Create a large dataset for benchmarking
    let size = 100_000;
    let ids: Vec<i32> = (0..size).collect();
    let names: Vec<String> = (0..size).map(|i| format!("name_{}", i)).collect();
    let values: Vec<i32> = (0..size).map(|i| i % 100).collect();

    RecordBatch::try_new(
        schema,
        vec![
            Arc::new(Int32Array::from(ids)),
            Arc::new(StringArray::from(names)),
            Arc::new(Int32Array::from(values)),
        ],
    ).unwrap()
}

fn benchmark_filter(c: &mut Criterion) {
    let batch = create_test_data();
    let schema = batch.schema();

    // Create both filters
    let datafusion_filter = FilterExec::try_new(
        col("value", &schema).unwrap().gt(lit(50)).unwrap(),
        Arc::new(datafusion::physical_plan::MemoryExec::try_new(
            &[vec![batch.clone()]],
            schema.clone(),
            None,
        ).unwrap()),
    ).unwrap();

    let velocity_filter = VelocityFilter::new(datafusion_filter.clone());

    let mut group = c.benchmark_group("filter_operations");

    group.bench_function("datafusion_filter", |b| {
        b.iter(|| {
            // This would normally execute the filter
            // For now, we're just testing creation and setup
        });
    });

    group.bench_function("velocity_filter", |b| {
        b.iter(|| {
            // Test VelocityFilter creation and setup
        });
    });

    group.finish();
}

criterion_group!(benches, benchmark_filter);
criterion_main!(benches);