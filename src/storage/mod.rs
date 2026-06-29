use crate::types::{Row, Schema, Table};
use crate::Result;
use crate::SqlError;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

pub mod buffer_pool;
pub mod disk;
pub mod page;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageEngine {
    tables: HashMap<String, Table>,
    data_dir: String,
}

impl StorageEngine {
    pub fn new(data_dir: &str) -> Self {
        let mut engine = StorageEngine {
            tables: HashMap::new(),
            data_dir: data_dir.to_string(),
        };
        if Path::new(data_dir).exists() {
            let _ = engine.load_all_tables();
        } else {
            let _ = fs::create_dir_all(data_dir);
        }
        engine
    }

    pub fn create_table(&mut self, name: &str, schema: Schema) -> Result<()> {
        if self.tables.contains_key(name) {
            return Err(SqlError::StorageError(format!(
                "Table '{}' already exists",
                name
            )));
        }
        let table = Table::new(name.to_string(), schema);
        self.tables.insert(name.to_string(), table);
        self.save_table(name)?;
        Ok(())
    }

    pub fn drop_table(&mut self, name: &str) -> Result<()> {
        if self.tables.remove(name).is_some() {
            let path = format!("{}/{}.json", self.data_dir, name);
            let _ = fs::remove_file(path);
            Ok(())
        } else {
            Err(SqlError::StorageError(format!(
                "Table '{}' not found",
                name
            )))
        }
    }

    pub fn get_table(&self, name: &str) -> Option<&Table> {
        self.tables.get(name)
    }

    pub fn get_table_mut(&mut self, name: &str) -> Option<&mut Table> {
        self.tables.get_mut(name)
    }

    pub fn scan_table(&self, name: &str) -> Result<Vec<Row>> {
        match self.tables.get(name) {
            Some(table) => Ok(table.rows.clone()),
            None => Err(SqlError::StorageError(format!(
                "Table '{}' not found",
                name
            ))),
        }
    }

    pub fn insert_row(&mut self, table_name: &str, row: Row) -> Result<()> {
        match self.tables.get_mut(table_name) {
            Some(table) => {
                table.insert(row);
                self.save_table(table_name)?;
                Ok(())
            }
            None => Err(SqlError::StorageError(format!(
                "Table '{}' not found",
                table_name
            ))),
        }
    }

    pub fn save_table(&self, name: &str) -> Result<()> {
        let path = format!("{}/{}.json", self.data_dir, name);
        if let Some(table) = self.tables.get(name) {
            let json = serde_json::to_string_pretty(table)
                .map_err(|e| SqlError::StorageError(format!("Serialization error: {}", e)))?;
            fs::write(&path, json)
                .map_err(|e| SqlError::StorageError(format!("Write error: {}", e)))?;
        }
        Ok(())
    }

    pub fn load_table(&mut self, name: &str) -> Result<()> {
        let path = format!("{}/{}.json", self.data_dir, name);
        if Path::new(&path).exists() {
            let content = fs::read_to_string(&path)
                .map_err(|e| SqlError::StorageError(format!("Read error: {}", e)))?;
            let table: Table = serde_json::from_str(&content)
                .map_err(|e| SqlError::StorageError(format!("Deserialization error: {}", e)))?;
            self.tables.insert(name.to_string(), table);
        }
        Ok(())
    }

    fn load_all_tables(&mut self) -> Result<()> {
        let entries = fs::read_dir(&self.data_dir)
            .map_err(|e| SqlError::StorageError(format!("Read dir error: {}", e)))?;
        for entry in entries {
            if let Ok(entry) = entry {
                let path = entry.path();
                if path.extension().map(|e| e == "json").unwrap_or(false) {
                    if let Some(name) = path.file_stem().and_then(|s| s.to_str()) {
                        let _ = self.load_table(name);
                    }
                }
            }
        }
        Ok(())
    }

    pub fn list_tables(&self) -> Vec<String> {
        self.tables.keys().cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{Column, DataType, Value};
    use std::fs;

    #[test]
    fn test_storage_engine() {
        let dir = "test_data_storage";
        let _ = fs::remove_dir_all(dir);
        let mut engine = StorageEngine::new(dir);

        let schema = Schema::new(vec![
            Column {
                name: "id".to_string(),
                data_type: DataType::Integer,
            },
            Column {
                name: "name".to_string(),
                data_type: DataType::Text,
            },
        ]);

        engine.create_table("users", schema).unwrap();
        engine
            .insert_row(
                "users",
                Row::new(vec![Value::Integer(1), Value::Text("Alice".to_string())]),
            )
            .unwrap();

        let rows = engine.scan_table("users").unwrap();
        assert_eq!(rows.len(), 1);

        let _ = fs::remove_dir_all(dir);
    }
}
