package com.domainforge.example.calculator.application.provided;

import com.domainforge.example.calculator.domain.Operator;

public interface Calculate {

    CalculationResult handle(CalculateCommand command);

    record CalculateCommand(double operandA, Operator operator, double operandB) {}

    record CalculationResult(String calculationId, double operandA, Operator operator, double operandB, double result) {}
}
