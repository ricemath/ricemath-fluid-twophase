package com.ricemath.fluidtwophase.kotlin

import java.io.File
import kotlin.system.exitProcess

private val root = File(".")
private val mainDir = File("kotlin/src/main/kotlin/com/ricemath/fluidtwophase/kotlin")

private fun check(condition: Boolean, text: () -> String) {
    if (!condition) throw IllegalStateException(text())
}

private fun camel(snake: String): String {
    val parts = snake.split("_")
    return parts[0] + parts.drop(1).joinToString("") { it.replaceFirstChar(Char::uppercase) }
}

private fun wrapperText(name: String): String = File(mainDir, name).readText()

private fun plainNames(): List<String> =
    Regex("(?m)^fun (\\w+)\\(").findAll(wrapperText("Functions.kt")).map { it.groupValues[1] }.toList()

private fun headerNames(): Set<String> {
    val names = sortedSetOf<String>()
    for (header in listOf("ricemath_fluidtwophase.h", "ricemath_fluid_twophase_uncertain.h")) {
        val text = File(root, "capi/include/$header").readText()
        Regex("\\b(rm_fluidtwophase_\\w+)\\(").findAll(text).forEach { names.add(it.groupValues[1]) }
    }
    return names
}

private fun listedNames(): Set<String> =
    File(root, "kotlin/not-in-this-package.tsv").readLines().filter { it.isNotBlank() }.map { line ->
        val cells = line.split("\t")
        check(cells.size == 2 && cells[1].isNotBlank()) { "a line of not-in-this-package.tsv needs a reason: $line" }
        cells[0]
    }.toSet()

/** Every function of the C headers has a call in the wrapper or a line with a reason. */
private fun coverage() {
    val names = headerNames()
    check(names.isNotEmpty()) { "no function name found in the C headers" }
    val listed = listedNames()
    val double = wrapperText("Functions.kt")
    val single = wrapperText("FunctionsF32.kt")
    val measured = wrapperText("FunctionsMeasured.kt")
    val missing = mutableListOf<String>()
    for (name in names) {
        if (name in listed) continue
        val base = name.removePrefix("rm_fluidtwophase_")
        val found = when {
            base.endsWith("_propagate_f32") -> false
            base.endsWith("_propagate") -> {
                val java = camel(base.removeSuffix("_propagate"))
                measured.contains("JavaFluidTwophase.$java(") && measured.contains("JavaFluidTwophase.${java}Propagate(")
            }
            base.endsWith("_f32") -> single.contains("JavaFluidTwophase.${camel(base.removeSuffix("_f32"))}(")
            else -> double.contains("JavaFluidTwophase.${camel(base)}(")
        }
        if (!found) missing.add(name)
    }
    check(missing.isEmpty()) { "no Kotlin call and no line in not-in-this-package.tsv for: ${missing.joinToString(" ")}" }
    println("coverage: ${names.size - listed.size} functions have a call, ${listed.size} have a listed reason")
}

private fun real(bits: String): Double = java.lang.Double.longBitsToDouble(java.lang.Long.parseUnsignedLong(bits, 16))

/** Returns null when a row agrees, else the difference. */
private fun compareRow(c: List<String>): String? {
    val single = c[1] == "f32"
    val id = c[2].toInt()
    val input = if (c[4].isEmpty()) DoubleArray(0) else c[4].split(" ").map(::real).toDoubleArray()
    val status = c[6].toLong()
    val field = if (c[7] == "-") "" else c[7]
    var result = 0.0
    var error: FluidTwophaseException? = null
    try {
        result = if (single) replayFloat(id, input).toDouble() else replayDouble(id, input)
    } catch (e: FluidTwophaseException) {
        error = e
    }
    if (status != 0L) {
        if (error == null) return "want an error, got a result"
        val position = (status ushr 8).toInt() - 1
        return if (error.kind().name.isEmpty() || error.inputPosition() != position || error.field() != field) {
            "want status $status field $field, got ${error.kind()} ${error.inputPosition()} ${error.field()}"
        } else {
            null
        }
    }
    if (error != null) return "unexpected error ${error.message}"
    if (c[5] == "-") return null
    val want = real(c[5])
    return if (single) {
        if (result.toFloat().toRawBits() == want.toFloat().toRawBits()) null else "f32 result bits differ"
    } else {
        if (result.toRawBits() == want.toRawBits()) null else "f64 result bits differ: $result vs $want"
    }
}

/** Replays the native result stream through the Kotlin functions, bit for bit as the Java test does. */
private fun replay() {
    val path = System.getenv("RICEMATH_FLUID_TWOPHASE_RESULTS")
    check(!path.isNullOrEmpty()) { "RICEMATH_FLUID_TWOPHASE_RESULTS names the results file" }
    var rows = 0
    var differences = 0
    var end = -1
    val seen = Array(2) { BooleanArray(replayNames.size) }
    for (line in File(path).readLines()) {
        if (line.startsWith("END ")) {
            end = line.substring(4).trim().toInt()
            continue
        }
        val c = line.split("\t")
        check(c.size == 8 && c[0] == "R") { "a result line has eight columns: $line" }
        rows++
        seen[if (c[1] == "f32") 1 else 0][c[2].toInt()] = true
        val problem = compareRow(c)
        if (problem != null) {
            differences++
            if (differences <= 10) System.err.println("${c[3]} ${c[1]} ${replayNames[c[2].toInt()]}: $problem")
        }
    }
    check(rows > 0) { "the stream has result lines" }
    check(rows == end) { "the row count $rows equals END $end" }
    check(differences == 0) { "$differences rows differ from the native results" }
    for (p in 0..1) {
        for ((id, name) in replayNames.withIndex()) {
            check(seen[p][id]) { "precision $p covers $name" }
        }
    }
    val unreplayed = plainNames().filter { it !in replayNames }
    for (name in unreplayed) println("no replay data: $name (the native result stream has no row for it)")
    println("replayed $rows rows; ${unreplayed.size} functions have no replay data")
}

private fun errors() {
    val water = phasesNew(rhoLiquid = 1000.0, rhoGas = 1.0, muLiquid = 1.0e-3, muGas = 1.0e-5)
    val bad = runCatching { homogeneousVoidFraction(x = 2.0, phases = water) }.exceptionOrNull()
    check(bad is FluidTwophaseException) { "quality 2 must be rejected" }
    bad as FluidTwophaseException
    check(bad.kind() == ErrorKind.INVALID_INPUT && bad.inputPosition() == 0) { "kind and place: ${bad.message}" }
    val density = runCatching { phasesNew(-1.0, 1.0, 1.0e-3, 1.0e-5) }.exceptionOrNull()
    check(density is FluidTwophaseException && (density.message ?: "").contains("INVALID_INPUT")) { "bad density" }
    val air = PhasesF32(1000.0f, 1.0f, 1.0e-3f, 1.0e-5f)
    val bad32 = runCatching { homogeneousVoidFraction(x = 2.0f, phases = air) }.exceptionOrNull()
    check(bad32 is FluidTwophaseException && bad32.kind() == ErrorKind.INVALID_INPUT) { "float form rejects x" }
    val plain = thomVoidFraction(0.3, 20.0)
    val one = thomVoidFraction(x = measured(0.3, 0.003), gamma = measured(20.0, 0.2))
    check(one.value().toRawBits() == plain.toRawBits()) { "the measured form has the plain bits" }
    check(one.stdDev() > 0.0) { "the standard deviation is positive" }
    val two = thomVoidFractionPropagate(doubleArrayOf(0.3, 20.0), doubleArrayOf(0.003, 0.2))
    check(two.value().toRawBits() == plain.toRawBits() && two.stdDev() == one.stdDev()) { "Propagate agrees" }
    check(version().isNotEmpty()) { "the version text is not empty" }
    check(CHISHOLM_C_TT == 20.0) { "the Chisholm constant" }
    println("errors: ok")
}

private fun section(text: String, start: String): String? {
    val begin = text.indexOf(start)
    if (begin < 0) return null
    val open = text.indexOf("```\n", begin)
    val close = text.indexOf("```", open + 4)
    return if (open < 0 || close < 0) null else text.substring(open + 4, close).trim()
}

/** The page has no preparation mark, a table line for each function, and the example output is true. */
private fun page() {
    val text = File(root, "kotlin/README.md").readText()
    check(!text.contains("package: in preparation")) { "the page still has the preparation mark" }
    check(text.contains("## Release notes")) { "the page has no Release notes" }
    val missing = plainNames().filter { !text.contains("| `$it` |") }
    check(missing.isEmpty()) { "no table line on the page for: ${missing.joinToString(" ")}" }
    val want = section(text, "\nOutput:\n")
    check(want != null) { "the page has no Output block" }
    val actual = File(System.getProperty("example.output", "target/kotlin/example.out")).readText().trim()
    check(actual == want) { "the example output differs from the page:\n$actual\n---\n$want" }
    println("page: ok")
}

fun main(args: Array<String>) {
    val name = args.firstOrNull() ?: ""
    try {
        when (name) {
            "coverage" -> coverage()
            "replay" -> replay()
            "errors" -> errors()
            "page" -> page()
            else -> throw IllegalArgumentException("unknown test '$name': coverage, replay, errors or page")
        }
    } catch (e: Exception) {
        System.err.println("FAIL $name: ${e.message}")
        throw e
    }
    exitProcess(0)
}
