package com.domainforge.example.calculator.application.query

import com.domainforge.example.calculator.domain.Calculation
import java.time.Instant

/**
 * Read model — denormalized projection for the query side, not a domain object.
 */
data class HistorySummary(
    val calculationId: String,
    val operandA: Double,
    val operandB: Double,
    val operator: String,
    val result: Double,
    val performedAt: Instant,
) {
    companion object {
        fun from(calculation: Calculation): HistorySummary = HistorySummary(
            calculation.id.value.toString(),
            calculation.operandA,
            calculation.operandB,
            calculation.operator.name.lowercase(),
            calculation.result,
            calculation.performedAt,
        )
    }
}
