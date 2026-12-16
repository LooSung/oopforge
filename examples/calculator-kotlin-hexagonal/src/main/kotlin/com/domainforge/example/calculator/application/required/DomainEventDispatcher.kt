package com.domainforge.example.calculator.application.required

import com.domainforge.example.calculator.domain.DomainEvent

interface DomainEventDispatcher {

    fun dispatch(events: List<DomainEvent>)
}
