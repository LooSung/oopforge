package com.domainforge.example.calculator.adapter.web

import com.domainforge.example.calculator.domain.Operator

data class CalculateRequest(val operandA: Double, val operator: Operator, val operandB: Double)
