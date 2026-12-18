//! Backend services (CSV parsing, aggregation, calendar, persistence, naming).

pub mod aggregator;
pub mod atomic_file;
pub mod calendar;
pub mod config_seed;
pub mod csv_parser;
pub mod employee_resolver;
pub mod employee_store;
pub mod embedded_resources;
pub mod holiday_store;
pub mod output_naming;
pub mod session_store;
pub mod settings_csv;
