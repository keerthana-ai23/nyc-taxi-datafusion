# NYC Taxi Data Analysis using Rust & DataFusion

## Project Overview
This project analyzes NYC Yellow Taxi trip data for the year 2025 using Rust and Apache DataFusion.

- Loads all monthly Parquet taxi trip files for 2025
- Runs aggregations using DataFusion SQL and DataFrame API
- Calculates trip statistics and revenue summaries
- Prints results to the terminal

## Dataset Source
NYC TLC Trip Record Data  
https://www.nyc.gov/site/tlc/about/tlc-trip-record-data.page

## How to Download Data
Download the Yellow Taxi 2025 Parquet files from the dataset page and place them inside the `data/` folder.

Example:

data/yellow_tripdata_2025-01.parquet

## How to Run the Project

Clone the repository and run:

cargo run

## Aggregations

### Aggregation 1 – Trips and Revenue by Month
Groups taxi trips by pickup month and calculates total trips, total revenue, and average fare.

### Aggregation 2 – Tip Behavior by Payment Type
Groups trips by payment type and calculates average tip amount and tip rate.

## Screenshot

![Output](screenshots/output.png)