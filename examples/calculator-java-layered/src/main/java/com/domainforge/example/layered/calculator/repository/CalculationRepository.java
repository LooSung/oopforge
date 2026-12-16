package com.domainforge.example.layered.calculator.repository;

import com.domainforge.example.layered.calculator.domain.Calculation;
import com.domainforge.example.layered.calculator.domain.CalculationId;

import java.util.Optional;

public interface CalculationRepository {

    void save(Calculation calculation);

    Optional<Calculation> findById(CalculationId id);
}
