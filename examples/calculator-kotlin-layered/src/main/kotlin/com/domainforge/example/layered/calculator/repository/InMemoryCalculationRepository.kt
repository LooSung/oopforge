package com.domainforge.example.layered.calculator.repository

import com.domainforge.example.layered.calculator.domain.Calculation
import com.domainforge.example.layered.calculator.domain.CalculationId
import org.springframework.stereotype.Repository
import java.util.concurrent.ConcurrentHashMap

@Repository
class InMemoryCalculationRepository : CalculationRepository {

    private val store = ConcurrentHashMap<CalculationId, Calculation>()

    override fun save(calculation: Calculation) {
        store[calculation.id] = calculation
    }

    override fun findById(id: CalculationId): Calculation? = store[id]
}
