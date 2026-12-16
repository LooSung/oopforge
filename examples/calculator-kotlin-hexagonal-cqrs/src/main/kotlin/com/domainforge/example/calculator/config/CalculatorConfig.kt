package com.domainforge.example.calculator.config

import com.domainforge.example.calculator.adapter.persistence.CalculationStore
import com.domainforge.example.calculator.adapter.persistence.InMemoryCalculationRepository
import com.domainforge.example.calculator.adapter.persistence.InMemoryHistoryQueryRepository
import com.domainforge.example.calculator.application.command.Calculate
import com.domainforge.example.calculator.application.command.CalculateCommandService
import com.domainforge.example.calculator.application.command.CalculationRepository
import com.domainforge.example.calculator.application.query.CalculationHistory
import com.domainforge.example.calculator.application.query.HistoryQueryRepository
import com.domainforge.example.calculator.application.query.HistoryQueryService
import org.springframework.context.annotation.Bean
import org.springframework.context.annotation.Configuration

@Configuration
class CalculatorConfig {

    @Bean
    fun calculationStore(): CalculationStore = CalculationStore()

    @Bean
    fun calculationRepository(store: CalculationStore): CalculationRepository = InMemoryCalculationRepository(store)

    @Bean
    fun historyQueryRepository(store: CalculationStore): HistoryQueryRepository =
        InMemoryHistoryQueryRepository(store)

    @Bean
    fun calculate(calculationRepository: CalculationRepository): Calculate =
        CalculateCommandService(calculationRepository)

    @Bean
    fun calculationHistory(historyQueryRepository: HistoryQueryRepository): CalculationHistory =
        HistoryQueryService(historyQueryRepository)
}
