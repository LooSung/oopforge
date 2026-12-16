package com.domainforge.example.calculator.application.service;

import com.domainforge.example.calculator.domain.DomainEvent;

public interface DomainEventHandler<T extends DomainEvent> {

    Class<T> eventType();

    void handle(T event);

    default void handleEvent(DomainEvent event) {
        handle(eventType().cast(event));
    }
}
