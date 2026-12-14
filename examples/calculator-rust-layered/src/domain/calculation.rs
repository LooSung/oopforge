use super::{CalculationId, DomainError, Operator};

#[derive(Debug, Clone)]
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
        let result = finite_result(operand_a, operator, operand_b)?;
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

/// The operands are checked too, because a finite result can hide a non-finite one
/// (`1 / inf` is `0`); `tests/calculation.rs` pins it.
fn finite_result(a: f64, operator: Operator, b: f64) -> Result<f64, DomainError> {
    if !(a.is_finite() && b.is_finite()) {
        return Err(DomainError::NonFiniteOperand);
    }
    let result = operator.apply(a, b)?;
    if !result.is_finite() {
        return Err(DomainError::NonFiniteResult);
    }
    Ok(result)
}
