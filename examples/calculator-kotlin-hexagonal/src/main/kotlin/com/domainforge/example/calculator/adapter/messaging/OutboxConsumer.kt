package com.domainforge.example.calculator.adapter.messaging

import com.domainforge.example.calculator.application.required.OutboxMessage

fun interface OutboxConsumer {

    fun consume(message: OutboxMessage)
}
