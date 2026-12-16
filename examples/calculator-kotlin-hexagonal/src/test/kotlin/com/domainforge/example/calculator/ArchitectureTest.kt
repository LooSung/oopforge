package com.domainforge.example.calculator

import com.tngtech.archunit.core.domain.JavaClasses
import com.tngtech.archunit.core.importer.ClassFileImporter
import com.tngtech.archunit.core.importer.ImportOption
import com.tngtech.archunit.lang.syntax.ArchRuleDefinition.noClasses
import org.junit.jupiter.api.Test

class ArchitectureTest {

    private val classes: JavaClasses = ClassFileImporter()
        .withImportOption(ImportOption.Predefined.DO_NOT_INCLUDE_TESTS)
        .importPackages(BASE)

    @Test
    fun domainIsFrameworkFree() {
        noClasses()
            .that().resideInAPackage("$BASE.domain..")
            .should().dependOnClassesThat().resideInAnyPackage("org.springframework..", "jakarta..")
            .check(classes)
    }

    @Test
    fun applicationDoesNotDependOnAdapters() {
        noClasses()
            .that().resideInAPackage("$BASE.application..")
            .should().dependOnClassesThat().resideInAPackage("$BASE.adapter..")
            .check(classes)
    }

    private companion object {
        const val BASE = "com.domainforge.example.calculator"
    }
}
