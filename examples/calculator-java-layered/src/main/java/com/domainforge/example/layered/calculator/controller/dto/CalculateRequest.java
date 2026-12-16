package com.domainforge.example.layered.calculator.controller.dto;

public record CalculateRequest(double operandA, com.domainforge.example.layered.calculator.domain.Operator operator, double operandB) {}
