package com.domainforge.example.calculator.domain

import java.time.Instant

class Calculation private constructor(
    val id: CalculationId,
    val operandA: Double,
    val operator: Operator,
    val operandB: Double,
    val result: Double,
    val performedAt: Instant,
) {
    companion object {
        fun perform(id: CalculationId, operandA: Double, operator: Operator, operandB: Double): Calculation {
            val result = operator.apply(operandA, operandB)
            return Calculation(id, operandA, operator, operandB, result, Instant.now())
        }
    }
}
