package com.domainforge.example.calculator.application.query

import com.domainforge.example.calculator.domain.CalculationId

/**
 * Outbound read port (query side) — returns read models, never aggregates.
 */
interface HistoryQueryRepository {

    fun listRecent(limit: Int): List<HistorySummary>

    fun findById(calculationId: CalculationId): HistorySummary?
}
