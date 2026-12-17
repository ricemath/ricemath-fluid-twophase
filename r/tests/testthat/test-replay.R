# Replays the repository's fixture stream (made by the Rust example `fixture_results`) through
# the R package. The stream path is in RICEMATH_FLUID_TWOPHASE_RESULTS (the gate sets it).
# Columns of an R line: R, precision, function number, label, input bits, expected bits, status,
# field. Bits are hexadecimal big-endian IEEE patterns.

hex_to_real <- function(h) {
  bytes <- as.raw(strtoi(substring(h, seq(1L, 15L, 2L), seq(2L, 16L, 2L)), 16L))
  readBin(bytes, "double", endian = "big")
}

real_to_hex <- function(x) {
  paste(as.character(writeBin(x, raw(), endian = "big")), collapse = "")
}

results_path <- Sys.getenv("RICEMATH_FLUID_TWOPHASE_RESULTS")

test_that("the results variable is set and the stream is complete", {
  expect_true(nzchar(results_path), info = "RICEMATH_FLUID_TWOPHASE_RESULTS is not set")
  lines <- readLines(results_path)
  expect_match(lines[length(lines)], "^END [0-9]+$")
  expect_equal(as.integer(sub("^END ", "", lines[length(lines)])), length(lines) - 1L)
})

lines <- if (nzchar(results_path)) readLines(results_path) else character(0)
rows <- strsplit(lines[grepl("^R\t", lines)], "\t", fixed = TRUE)

test_that("the function table of R equals the table of C", {
  expect_identical(names(fluidtwophase:::.spec), fluidtwophase:::.function_names())
})

test_that("every function of the stream gives the bits, status and field of the C library", {
  expect_gt(length(rows), 0L)
  differences <- character(0)
  seen <- character(0)
  for (r in rows) {
    id <- as.integer(r[3L])
    single <- r[2L] == "f32"
    seen <- union(seen, paste(r[2L], id))
    args <- vapply(strsplit(r[5L], " ", fixed = TRUE)[[1L]], hex_to_real, numeric(1L),
                   USE.NAMES = FALSE)
    got <- fluidtwophase:::.rm_call(id, args, single)
    want_field <- if (r[8L] == "-") "" else r[8L]
    got_bits <- if (got$status == 0L) real_to_hex(got$value) else "-"
    if (got$status != as.integer(r[7L]) || got_bits != r[6L] || got$field != want_field) {
      differences <- c(differences, sprintf("%s %s: want %s/%s/%s got %d/%s/%s", r[2L], r[4L],
                                            r[7L], r[6L], r[8L], got$status, got_bits,
                                            got$field))
    }
  }
  expect_identical(head(differences, 5L), character(0))
  expect_length(seen, 2L * length(fluidtwophase:::.spec))
})

test_that("public functions give the same value as the C call for each stream function", {
  for (id in seq_along(fluidtwophase:::.spec) - 1L) {
    r <- Filter(function(x) x[2L] == "f64" && as.integer(x[3L]) == id && x[7L] == "0", rows)[[1L]]
    args <- vapply(strsplit(r[5L], " ", fixed = TRUE)[[1L]], hex_to_real, numeric(1L),
                   USE.NAMES = FALSE)
    name <- names(fluidtwophase:::.spec)[id + 1L]
    argnames <- fluidtwophase:::.spec[[id + 1L]]
    call_args <- list()
    pos <- 1L
    for (a in argnames) {
      n <- if (grepl("^phases", a)) 4L else 1L
      call_args[[a]] <- args[pos:(pos + n - 1L)]
      pos <- pos + n
    }
    value <- do.call(get(name, asNamespace("fluidtwophase")), call_args)
    expect_identical(real_to_hex(value), r[6L], info = name)
  }
})

test_that("rejected input is an R error with status and field, and R keeps running", {
  bad <- Filter(function(x) x[7L] != "0", rows)
  expect_gt(length(bad), 0L)
  r <- bad[[1L]]
  args <- vapply(strsplit(r[5L], " ", fixed = TRUE)[[1L]], hex_to_real, numeric(1L),
                 USE.NAMES = FALSE)
  # x outside [0, 1] is rejected by every function that takes a quality.
  p <- phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
  err <- tryCatch(homogeneous_void_fraction(2, p), error = function(e) e)
  expect_s3_class(err, "fluidtwophase_error")
  expect_equal(err$status %% 256L, 1L)
  expect_equal(fluidtwophase_error_kind(err$status), "invalid_input")
  expect_identical(err$field, "x")
  expect_error(homogeneous_void_fraction(NaN, p), class = "fluidtwophase_error")
  expect_error(homogeneous_void_fraction(0.5, phases(-1, 1, 1, 1)),
               class = "fluidtwophase_error")
  # a wrong shape is a plain R error
  expect_error(homogeneous_void_fraction(0.5, c(1, 2)), "length 4")
  expect_error(homogeneous_void_fraction("a", p), "length 1")
  expect_error(fluidtwophase:::.rm_call(9999L, 1), "unknown function number")
  # the process is still alive and gives a right value
  expect_equal(homogeneous_void_fraction(0, p), 0)
  expect_equal(homogeneous_void_fraction(1, p), 1)
  expect_true(is.finite(homogeneous_void_fraction(0.5, p, single = TRUE)))
})

test_that("the version string comes from the C library", {
  expect_match(fluidtwophase_version(), "^[0-9]+\\.[0-9]+")
})
