use std::time::SystemTime;

use crate::{CalculationId, DomainError, Operator};

#[derive(Debug, Clone)]
pub struct Calculation {
    id: CalculationId,
    operand_a: f64,
    operator: Operator,
    operand_b: f64,
    result: f64,
    performed_at: SystemTime,
}

impl Calculation {
    pub fn perform(
        id: CalculationId,
        operand_a: f64,
        operator: Operator,
        operand_b: f64,
    ) -> Result<Self, DomainError> {
        let result = Self::finite_result(operand_a, operator, operand_b)?;
        Ok(Self {
            id,
            operand_a,
            operator,
            operand_b,
            result,
            performed_at: SystemTime::now(),
        })
    }

    fn finite_result(
        operand_a: f64,
        operator: Operator,
        operand_b: f64,
    ) -> Result<f64, DomainError> {
        if !(operand_a.is_finite() && operand_b.is_finite()) {
            return Err(DomainError::NonFiniteOperand);
        }
        let result = operator.apply(operand_a, operand_b)?;
        if result.is_finite() {
            Ok(result)
        } else {
            Err(DomainError::NonFiniteResult)
        }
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

    pub fn performed_at(&self) -> SystemTime {
        self.performed_at
    }
}
