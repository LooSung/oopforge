package com.domainforge.example.calculator.domain;

import org.junit.jupiter.api.Test;

import java.util.List;

import static org.assertj.core.api.Assertions.assertThat;
import static org.assertj.core.api.Assertions.assertThatThrownBy;

class CalculationTest {

    @Test
    void performsAddition() {
        Calculation calculation = Calculation.perform(CalculationId.generate(), 2, Operator.ADD, 3);

        assertThat(calculation.result()).isEqualTo(5.0);

        List<DomainEvent> events = calculation.popEvents();
        assertThat(events).hasSize(1);
        assertThat(events.get(0)).isInstanceOf(CalculationPerformed.class);
        CalculationPerformed event = (CalculationPerformed) events.get(0);
        assertThat(event.calculationId()).isEqualTo(calculation.id());
        assertThat(event.result()).isEqualTo(5.0);
        assertThat(calculation.popEvents()).isEmpty();
    }

    @Test
    void divideByZeroThrows() {
        assertThatThrownBy(() -> Calculation.perform(CalculationId.generate(), 1, Operator.DIVIDE, 0))
                .isInstanceOf(IllegalArgumentException.class);
    }
}
