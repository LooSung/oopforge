use crate::domain_error::finite;
use crate::{CalculationId, DomainError, Operator};

#[derive(Debug, Clone, PartialEq)]
pub struct Calculation {
    id: CalculationId,
    operand_a: f64,
    operator: Operator,
    operand_b: f64,
    result: f64,
}

impl Calculation {
    pub fn perform(
        id: CalculationId,
        operand_a: f64,
        operator: Operator,
        operand_b: f64,
    ) -> Result<Self, DomainError> {
        finite_operands(operand_a, operand_b)?;
        let result = finite(
            operator.apply(operand_a, operand_b)?,
            DomainError::NonFiniteResult,
        )?;
        Ok(Self {
            id,
            operand_a,
            operator,
            operand_b,
            result,
        })
    }

    /// For the feature's private `app::db` only. A `REAL` column stores an infinity, so the
    /// finite checks run again; the stored result is not recomputed.
    pub fn restore(
        id: CalculationId,
        operand_a: f64,
        operator: Operator,
        operand_b: f64,
        result: f64,
    ) -> Result<Self, DomainError> {
        finite_operands(operand_a, operand_b)?;
        let result = finite(result, DomainError::NonFiniteResult)?;
        Ok(Self {
            id,
            operand_a,
            operator,
            operand_b,
            result,
        })
    }

    pub fn id(&self) -> CalculationId {
        self.id
    }

    pub fn operand_a(&self) -> f64 {
        self.operand_a
    }

    pub fn operator(&self) -> Operator {
        self.operator
    }

    pub fn operand_b(&self) -> f64 {
        self.operand_b
    }

    pub fn result(&self) -> f64 {
        self.result
    }
}

fn finite_operands(operand_a: f64, operand_b: f64) -> Result<(), DomainError> {
    finite(operand_a, DomainError::NonFiniteOperand)?;
    finite(operand_b, DomainError::NonFiniteOperand)?;
    Ok(())
}
