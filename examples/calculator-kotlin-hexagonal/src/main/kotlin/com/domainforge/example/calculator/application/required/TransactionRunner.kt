package com.domainforge.example.calculator.application.required

interface TransactionRunner {

    fun <T> run(work: () -> T): T
}
