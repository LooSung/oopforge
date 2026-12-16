package com.domainforge.example.calculator.application.service

import com.domainforge.example.calculator.domain.DomainEvent

interface DomainEventHandler<T : DomainEvent> {

    fun eventType(): Class<T>

    fun handle(event: T)

    fun handleEvent(event: DomainEvent) {
        handle(eventType().cast(event))
    }
}
