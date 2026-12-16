package com.domainforge.example.calculator.adapter.web

import com.domainforge.example.calculator.application.query.CalculationHistory
import com.domainforge.example.calculator.domain.CalculationId
import org.springframework.http.ResponseEntity
import org.springframework.web.bind.annotation.GetMapping
import org.springframework.web.bind.annotation.PathVariable
import org.springframework.web.bind.annotation.RequestMapping
import org.springframework.web.bind.annotation.RequestParam
import org.springframework.web.bind.annotation.RestController

@RestController
@RequestMapping("/api/v1/calculations")
class CalculatorQueryController(private val history: CalculationHistory) {

    @GetMapping("/history")
    fun listHistory(@RequestParam(defaultValue = "20") limit: Int): HistoryListResponse {
        val items = history.listRecent(limit).map { HistoryEntryResponse.from(it) }
        return HistoryListResponse(items)
    }

    @GetMapping("/{calculationId}")
    fun getCalculation(@PathVariable calculationId: String): ResponseEntity<HistoryEntryResponse> =
        history.findById(CalculationId.of(calculationId))
            ?.let { ResponseEntity.ok(HistoryEntryResponse.from(it)) }
            ?: ResponseEntity.notFound().build()
}
