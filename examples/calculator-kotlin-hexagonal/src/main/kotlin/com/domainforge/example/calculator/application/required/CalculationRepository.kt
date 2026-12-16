package com.domainforge.example.calculator.application.required

import com.domainforge.example.calculator.domain.Calculation
import com.domainforge.example.calculator.domain.CalculationId

interface CalculationRepository {

    fun save(calculation: Calculation)

    fun findById(id: CalculationId): Calculation?
}
