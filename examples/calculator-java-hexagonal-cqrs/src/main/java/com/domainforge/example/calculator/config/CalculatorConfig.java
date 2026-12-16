package com.domainforge.example.calculator.config;

import com.domainforge.example.calculator.adapter.persistence.CalculationStore;
import com.domainforge.example.calculator.adapter.persistence.InMemoryCalculationRepository;
import com.domainforge.example.calculator.adapter.persistence.InMemoryHistoryQueryRepository;
import com.domainforge.example.calculator.application.command.Calculate;
import com.domainforge.example.calculator.application.command.CalculateCommandService;
import com.domainforge.example.calculator.application.command.CalculationRepository;
import com.domainforge.example.calculator.application.query.CalculationHistory;
import com.domainforge.example.calculator.application.query.HistoryQueryRepository;
import com.domainforge.example.calculator.application.query.HistoryQueryService;
import org.springframework.context.annotation.Bean;
import org.springframework.context.annotation.Configuration;

@Configuration
public class CalculatorConfig {

    @Bean
    CalculationStore calculationStore() {
        return new CalculationStore();
    }

    @Bean
    CalculationRepository calculationRepository(CalculationStore store) {
        return new InMemoryCalculationRepository(store);
    }

    @Bean
    HistoryQueryRepository historyQueryRepository(CalculationStore store) {
        return new InMemoryHistoryQueryRepository(store);
    }

    @Bean
    Calculate calculate(CalculationRepository calculationRepository) {
        return new CalculateCommandService(calculationRepository);
    }

    @Bean
    CalculationHistory calculationHistory(HistoryQueryRepository historyQueryRepository) {
        return new HistoryQueryService(historyQueryRepository);
    }
}
