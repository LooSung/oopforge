package com.domainforge.example.calculator.adapter.persistence

import com.domainforge.example.calculator.application.command.CalculationRepository
import com.domainforge.example.calculator.application.query.HistorySummary
import com.domainforge.example.calculator.domain.Calculation

/**
 * Write adapter: persists the aggregate and projects the read model.
 */
class InMemoryCalculationRepository(private val store: CalculationStore) : CalculationRepository {

    override fun save(calculation: Calculation) {
        store.putCalculation(calculation)
        store.appendHistory(HistorySummary.from(calculation))
    }
}
