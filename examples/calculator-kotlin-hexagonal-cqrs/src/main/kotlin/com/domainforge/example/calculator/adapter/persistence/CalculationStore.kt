package com.domainforge.example.calculator.adapter.persistence

import com.domainforge.example.calculator.application.query.HistorySummary
import com.domainforge.example.calculator.domain.Calculation
import com.domainforge.example.calculator.domain.CalculationId
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.CopyOnWriteArrayList

/**
 * Shared in-memory backing store: write model (aggregates) + read projection
 * (history). Both adapters depend on this one store so a command is visible to
 * later queries.
 */
class CalculationStore {

    private val calculations = ConcurrentHashMap<CalculationId, Calculation>()
    private val history = CopyOnWriteArrayList<HistorySummary>()

    fun putCalculation(calculation: Calculation) {
        calculations[calculation.id] = calculation
    }

    fun appendHistory(summary: HistorySummary) {
        history.add(summary)
    }

    fun historySnapshot(): List<HistorySummary> = history.toList()
}
