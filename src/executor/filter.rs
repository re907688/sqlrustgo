use crate::executor::{Executor, ResultSet};
use crate::parser::parser::Condition;
use crate::types::Schema;
use crate::types::{Row, Value};
use crate::Result;

pub struct Filter {
    child: Box<dyn Executor>,
    condition: Condition,
}

impl Filter {
    pub fn new(child: Box<dyn Executor>, condition: Condition) -> Self {
        Filter { child, condition }
    }

    fn evaluate_condition(&self, row: &Row, condition: &Condition) -> bool {
        match condition {
            Condition::Equal(col, val) => self.compare(row, col, val, |a, b| a == b),
            Condition::NotEqual(col, val) => self.compare(row, col, val, |a, b| a != b),
            Condition::Less(col, val) => self.compare(row, col, val, |a, b| a < b),
            Condition::Greater(col, val) => self.compare(row, col, val, |a, b| a > b),
            Condition::LessEqual(col, val) => self.compare(row, col, val, |a, b| a <= b),
            Condition::GreaterEqual(col, val) => self.compare(row, col, val, |a, b| a >= b),
            Condition::And(left, right) => {
                self.evaluate_condition(row, left) && self.evaluate_condition(row, right)
            }
            Condition::Or(left, right) => {
                self.evaluate_condition(row, left) || self.evaluate_condition(row, right)
            }
        }
    }

    fn compare<F>(&self, row: &Row, col: &str, val: &crate::parser::parser::ValueExpr, f: F) -> bool
    where
        F: Fn(&Value, &Value) -> bool,
    {
        let schema = self.child.schema();
        let col_idx = match schema.columns.iter().position(|c| c.name == col) {
            Some(idx) => idx,
            None => return false,
        };
        let row_val = &row.values[col_idx];
        let cond_val = match val {
            crate::parser::parser::ValueExpr::Number(n) => Value::Float(*n),
            crate::parser::parser::ValueExpr::String(s) => Value::Text(s.clone()),
            crate::parser::parser::ValueExpr::Boolean(b) => Value::Boolean(*b),
            crate::parser::parser::ValueExpr::Null => Value::Null,
        };
        f(row_val, &cond_val)
    }
}

impl Executor for Filter {
    fn execute(&mut self) -> Result<ResultSet> {
        let mut result = ResultSet::new(self.child.schema().clone());
        let child_result = self.child.execute()?;
        for row in child_result.rows {
            if self.evaluate_condition(&row, &self.condition) {
                result.add_row(row);
            }
        }
        Ok(result)
    }

    fn schema(&self) -> &Schema {
        self.child.schema()
    }
}
