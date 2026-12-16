package com.domainforge.example.calculator.application.service

import com.domainforge.example.calculator.application.integration.CalculationPerformedV1
import com.domainforge.example.calculator.application.required.OutboxMessage
import com.domainforge.example.calculator.application.required.OutboxPort
import com.domainforge.example.calculator.domain.CalculationPerformed

class CalculationPerformedHandler(private val outbox: OutboxPort) : DomainEventHandler<CalculationPerformed> {

    override fun eventType(): Class<CalculationPerformed> = CalculationPerformed::class.java

    override fun handle(event: CalculationPerformed) {
        val payload = CalculationPerformedV1(
            CalculationPerformedV1.SCHEMA_VERSION,
            event.calculationId.value.toString(),
            event.result,
            event.occurredAt,
        )
        outbox.append(
            OutboxMessage(
                event.eventId,
                payload.calculationId,
                CalculationPerformedV1::class.java.simpleName,
                payload,
                event.occurredAt,
            ),
        )
    }
}
