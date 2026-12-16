package com.domainforge.example.calculator.application.service;

import com.domainforge.example.calculator.application.required.DomainEventDispatcher;
import com.domainforge.example.calculator.domain.DomainEvent;

import java.util.List;

public final class SynchronousDomainEventDispatcher implements DomainEventDispatcher {

    private final List<DomainEventHandler<?>> handlers;

    public SynchronousDomainEventDispatcher(List<DomainEventHandler<?>> handlers) {
        this.handlers = List.copyOf(handlers);
    }

    @Override
    public void dispatch(List<DomainEvent> events) {
        events.forEach(this::dispatch);
    }

    private void dispatch(DomainEvent event) {
        handlers.stream()
                .filter(handler -> handler.eventType().isInstance(event))
                .forEach(handler -> handler.handleEvent(event));
    }
}
