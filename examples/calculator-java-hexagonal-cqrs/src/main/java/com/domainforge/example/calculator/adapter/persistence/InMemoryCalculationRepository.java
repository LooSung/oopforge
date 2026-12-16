package com.domainforge.example.calculator.adapter.persistence;

import com.domainforge.example.calculator.application.command.CalculationRepository;
import com.domainforge.example.calculator.application.query.HistorySummary;
import com.domainforge.example.calculator.domain.Calculation;

/**
 * Write adapter: persists the aggregate and projects the read model.
 */
public class InMemoryCalculationRepository implements CalculationRepository {

    private final CalculationStore store;

    public InMemoryCalculationRepository(CalculationStore store) {
        this.store = store;
    }

    @Override
    public void save(Calculation calculation) {
        store.putCalculation(calculation);
        store.appendHistory(HistorySummary.from(calculation));
    }
}
