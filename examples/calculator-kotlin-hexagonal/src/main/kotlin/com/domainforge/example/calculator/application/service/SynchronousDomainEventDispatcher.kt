package com.domainforge.example.calculator.application.service

import com.domainforge.example.calculator.application.required.DomainEventDispatcher
import com.domainforge.example.calculator.domain.DomainEvent

class SynchronousDomainEventDispatcher(handlers: List<DomainEventHandler<*>>) : DomainEventDispatcher {

    private val handlers: List<DomainEventHandler<*>> = handlers.toList()

    override fun dispatch(events: List<DomainEvent>) {
        events.forEach { dispatch(it) }
    }

    private fun dispatch(event: DomainEvent) {
        handlers
            .filter { it.eventType().isInstance(event) }
            .forEach { it.handleEvent(event) }
    }
}
