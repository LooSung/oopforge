package com.domainforge.example.calculator.application.command

import com.domainforge.example.calculator.adapter.persistence.CalculationStore
import com.domainforge.example.calculator.adapter.persistence.InMemoryCalculationRepository
import com.domainforge.example.calculator.domain.CalculationId
import com.domainforge.example.calculator.domain.Operator
import org.assertj.core.api.Assertions.assertThat
import org.junit.jupiter.api.Test

class CalculateCommandServiceTest {

    @Test
    fun returnsIdNotReadModel() {
        val service: Calculate = CalculateCommandService(
            InMemoryCalculationRepository(CalculationStore()),
        )

        val id: CalculationId = service.handle(Calculate.CalculateCommand(10.0, Operator.ADD, 5.0))

        assertThat(id).isNotNull()
        assertThat(id.value).isNotNull()
    }
}
