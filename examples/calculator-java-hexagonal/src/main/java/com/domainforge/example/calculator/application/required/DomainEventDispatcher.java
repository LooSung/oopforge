package com.domainforge.example.calculator.application.required;

import com.domainforge.example.calculator.domain.DomainEvent;

import java.util.List;

public interface DomainEventDispatcher {

    void dispatch(List<DomainEvent> events);
}
