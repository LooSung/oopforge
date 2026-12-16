package com.domainforge.example.calculator.adapter.messaging;

import com.domainforge.example.calculator.application.required.OutboxMessage;

@FunctionalInterface
public interface OutboxConsumer {

    void consume(OutboxMessage message);
}
