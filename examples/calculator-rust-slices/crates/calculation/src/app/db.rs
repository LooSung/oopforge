//! Every statement of the calculation feature, run on the real engine by this crate's tests.
//! Private to `app`: `http` cannot name it (E0603).

use domain::{Calculation, CalculationId, Operator};
use sqlx::Row;
use sqlx::sqlite::SqliteRow;
use store::Db;

use super::CalculationError;

const CREATE_TABLE: &str = "CREATE TABLE IF NOT EXISTS calculations (
    id TEXT PRIMARY KEY,
    operand_a REAL NOT NULL,
    operator TEXT NOT NULL CHECK (operator IN ('add', 'subtract', 'multiply', 'divide')),
    operand_b REAL NOT NULL,
    result REAL NOT NULL
)";
const INSERT: &str = "INSERT INTO calculations (id, operand_a, operator, operand_b, result)
    VALUES (?, ?, ?, ?, ?)";
const SELECT_BY_ID: &str =
    "SELECT operand_a, operator, operand_b, result FROM calculations WHERE id = ?";

/// The last place the cause exists: it is logged here and the feature error carries none.
impl From<sqlx::Error> for CalculationError {
    fn from(cause: sqlx::Error) -> Self {
        tracing::error!(%cause, "A calculation statement failed");
        Self::Failed
    }
}

pub(super) async fn create_table(db: &Db) -> Result<(), CalculationError> {
    sqlx::query(CREATE_TABLE).execute(db.pool()).await?;
    Ok(())
}

pub(super) async fn insert(db: &Db, calculation: &Calculation) -> Result<(), CalculationError> {
    sqlx::query(INSERT)
        .bind(calculation.id().to_string())
        .bind(calculation.operand_a())
        .bind(operator_name(calculation.operator()))
        .bind(calculation.operand_b())
        .bind(calculation.result())
        .execute(db.pool())
        .await?;
    Ok(())
}

pub(super) async fn find(
    db: &Db,
    id: &CalculationId,
) -> Result<Option<Calculation>, CalculationError> {
    let row = sqlx::query(SELECT_BY_ID)
        .bind(id.to_string())
        .fetch_optional(db.pool())
        .await?;
    row.map(|row| restore(*id, &row)).transpose()
}

fn restore(id: CalculationId, row: &SqliteRow) -> Result<Calculation, CalculationError> {
    let name: String = row.try_get("operator")?;
    let operator = operator_named(&name).ok_or_else(|| corrupt(id, "operator"))?;
    Calculation::restore(
        id,
        row.try_get("operand_a")?,
        operator,
        row.try_get("operand_b")?,
        row.try_get("result")?,
    )
    .map_err(|_| corrupt(id, "a non-finite number"))
}

fn corrupt(id: CalculationId, what: &str) -> CalculationError {
    tracing::error!(%id, what, "A stored calculation breaks a domain rule");
    CalculationError::Failed
}

fn operator_name(operator: Operator) -> &'static str {
    match operator {
        Operator::Add => "add",
        Operator::Subtract => "subtract",
        Operator::Multiply => "multiply",
        Operator::Divide => "divide",
    }
}

fn operator_named(name: &str) -> Option<Operator> {
    match name {
        "add" => Some(Operator::Add),
        "subtract" => Some(Operator::Subtract),
        "multiply" => Some(Operator::Multiply),
        "divide" => Some(Operator::Divide),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn refuses_a_second_row_with_the_same_id() {
        let db = Db::connect("sqlite::memory:").await.unwrap();
        create_table(&db).await.unwrap();
        let id = CalculationId::from(7);
        let first = Calculation::perform(id, 8.0, Operator::Divide, 2.0).unwrap();
        let second = Calculation::perform(id, 1.0, Operator::Add, 1.0).unwrap();

        insert(&db, &first).await.unwrap();
        let refused = insert(&db, &second).await;

        assert_eq!(refused, Err(CalculationError::Failed));
        assert_eq!(find(&db, &id).await.unwrap(), Some(first));
    }
}
