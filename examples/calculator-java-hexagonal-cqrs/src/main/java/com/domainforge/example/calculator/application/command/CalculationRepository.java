package com.domainforge.example.calculator.application.command;

import com.domainforge.example.calculator.domain.Calculation;

/**
 * Outbound write port (command side) — persists the aggregate.
 */
public interface CalculationRepository {

    void save(Calculation calculation);
}
