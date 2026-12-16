package com.domainforge.example.calculator.adapter.web

import com.domainforge.example.calculator.application.query.HistorySummary

data class HistoryEntryResponse(
    val calculationId: String,
    val operandA: Double,
    val operandB: Double,
    val operator: String,
    val result: Double,
    val performedAt: String,
) {
    companion object {
        fun from(summary: HistorySummary): HistoryEntryResponse = HistoryEntryResponse(
            summary.calculationId,
            summary.operandA,
            summary.operandB,
            summary.operator,
            summary.result,
            summary.performedAt.toString(),
        )
    }
}
