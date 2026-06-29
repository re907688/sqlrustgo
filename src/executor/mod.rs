use crate::types::{Row, Schema};
use crate::Result;

pub mod filter;
pub mod table_scan;

pub trait Executor {
    fn execute(&mut self) -> Result<ResultSet>;
    fn schema(&self) -> &Schema;
}

#[derive(Debug, Clone)]
pub struct ResultSet {
    pub schema: Schema,
    pub rows: Vec<Row>,
}

impl ResultSet {
    pub fn new(schema: Schema) -> Self {
        ResultSet {
            schema,
            rows: Vec::new(),
        }
    }

    pub fn add_row(&mut self, row: Row) {
        self.rows.push(row);
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }
}

pub fn print_result(result: &ResultSet) {
    if result.is_empty() {
        println!("(0 rows)");
        return;
    }

    let headers: Vec<String> = result
        .schema
        .columns
        .iter()
        .map(|c| c.name.clone())
        .collect();
    println!("{}", headers.join(" | "));
    println!("{}", "-".repeat(40));

    for row in &result.rows {
        let values: Vec<String> = row.values.iter().map(|v| v.to_string()).collect();
        println!("{}", values.join(" | "));
    }
    println!("({} rows)", result.rows.len());
}
