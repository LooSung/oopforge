package com.domainforge.example.calculator.application.command;

import com.domainforge.example.calculator.domain.CalculationId;
import com.domainforge.example.calculator.domain.Operator;

/**
 * Inbound command port (write side). Returns only the new aggregate's ID —
 * never read-shaped data — keeping the command/query split honest.
 */
public interface Calculate {

    CalculationId handle(CalculateCommand command);

    record CalculateCommand(double operandA, Operator operator, double operandB) {}
}
