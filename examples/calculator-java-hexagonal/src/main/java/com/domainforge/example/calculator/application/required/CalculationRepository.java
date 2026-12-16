package com.domainforge.example.calculator.application.required;

import com.domainforge.example.calculator.domain.Calculation;
import com.domainforge.example.calculator.domain.CalculationId;

import java.util.Optional;

public interface CalculationRepository {

    void save(Calculation calculation);

    Optional<Calculation> findById(CalculationId id);
}
