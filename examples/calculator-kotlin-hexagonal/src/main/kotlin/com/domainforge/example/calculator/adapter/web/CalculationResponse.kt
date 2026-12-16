package com.domainforge.example.calculator.adapter.web

data class CalculationResponse(
    val calculationId: String,
    val operandA: Double,
    val operator: String,
    val operandB: Double,
    val result: Double,
)
