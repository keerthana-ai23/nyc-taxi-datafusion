use datafusion::prelude::*;
use datafusion::arrow::util::pretty::print_batches;

#[tokio::main]
async fn main() -> datafusion::error::Result<()> {

    println!("Loading NYC Taxi Data...");

    let ctx = SessionContext::new();

    // Load all parquet files
    ctx.register_parquet(
        "taxi",
        "data/yellow_tripdata_2025-*.parquet",
        ParquetReadOptions::default(),
    )
    .await?;

    println!("Data loaded successfully!");

    // ---------------------------------------------------
    // AGGREGATION 1 : SQL
    // Trips and revenue by month
    // ---------------------------------------------------

    println!("\nAggregation 1 (SQL)");

    let df = ctx.sql("
        SELECT
            EXTRACT(MONTH FROM tpep_pickup_datetime) AS month,
            COUNT(*) AS trip_count,
            SUM(total_amount) AS total_revenue,
            AVG(fare_amount) AS avg_fare
        FROM taxi
        GROUP BY month
        ORDER BY month
    ").await?;

    let results = df.collect().await?;
    print_batches(&results)?;

    // ---------------------------------------------------
    // AGGREGATION 1 : DataFrame API
    // ---------------------------------------------------

    println!("\nAggregation 1 (DataFrame API)");

    let df_api = ctx.table("taxi").await?;

    let df_api = df_api
        .aggregate(
            vec![col("tpep_pickup_datetime")],
            vec![
                count(lit(1)).alias("trip_count"),
                sum(col("total_amount")).alias("total_revenue"),
                avg(col("fare_amount")).alias("avg_fare"),
            ],
        )?;

    let results_api = df_api.collect().await?;
    print_batches(&results_api)?;

    // ---------------------------------------------------
    // AGGREGATION 2 : SQL
    // Tip behavior by payment type
    // ---------------------------------------------------

    println!("\nAggregation 2 (SQL)");

    let df2 = ctx.sql("
        SELECT
            payment_type,
            COUNT(*) AS trip_count,
            AVG(tip_amount) AS avg_tip,
            SUM(tip_amount) / SUM(total_amount) AS tip_rate
        FROM taxi
        GROUP BY payment_type
        ORDER BY trip_count DESC
    ").await?;

    let results2 = df2.collect().await?;
    print_batches(&results2)?;

    // ---------------------------------------------------
    // AGGREGATION 2 : DataFrame API
    // ---------------------------------------------------

    println!("\nAggregation 2 (DataFrame API)");

    let df_api2 = ctx.table("taxi").await?;

    let df_api2 = df_api2.aggregate(
        vec![col("payment_type")],
        vec![
            count(lit(1)).alias("trip_count"),
            avg(col("tip_amount")).alias("avg_tip"),
            sum(col("tip_amount")).alias("total_tip"),
            sum(col("total_amount")).alias("total_amount"),
        ],
    )?;

    let results_api2 = df_api2.collect().await?;
    print_batches(&results_api2)?;

    println!("\nAll aggregations completed successfully!");

    Ok(())
}