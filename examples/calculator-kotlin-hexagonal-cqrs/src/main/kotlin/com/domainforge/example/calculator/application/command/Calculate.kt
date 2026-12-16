package com.domainforge.example.calculator.application.command

import com.domainforge.example.calculator.domain.CalculationId
import com.domainforge.example.calculator.domain.Operator

/**
 * Inbound command port (write side). Returns only the new aggregate's ID —
 * never read-shaped data — keeping the command/query split honest.
 */
interface Calculate {

    fun handle(command: CalculateCommand): CalculationId

    data class CalculateCommand(val operandA: Double, val operator: Operator, val operandB: Double)
}
