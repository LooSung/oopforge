package com.domainforge.example.calculator.adapter.web;

import com.domainforge.example.calculator.domain.Operator;

public record CalculateRequest(double operandA, Operator operator, double operandB) {}
