use crate::executor::{Executor, ResultSet};
use crate::storage::StorageEngine;
use crate::types::Schema;
use crate::Result;

pub struct TableScan {
    schema: Schema,
    table_name: String,
    storage: StorageEngine,
}

impl TableScan {
    pub fn new(table_name: String, schema: Schema, storage: StorageEngine) -> Self {
        TableScan {
            schema,
            table_name,
            storage,
        }
    }
}

impl Executor for TableScan {
    fn execute(&mut self) -> Result<ResultSet> {
        let mut result = ResultSet::new(self.schema.clone());
        let rows = self.storage.scan_table(&self.table_name)?;
        for row in rows {
            result.add_row(row);
        }
        Ok(result)
    }

    fn schema(&self) -> &Schema {
        &self.schema
    }
}
