test_that("phases, status codes, constants and the version work", {
  p <- phases(998.2, 1.204, 0.001002, 1.81e-05)
  expect_identical(unname(p), c(998.2, 1.204, 0.001002, 1.81e-05))
  expect_length(phases_f32(998.2, 1.204, 0.001002, 1.81e-05), 4)
  bad <- tryCatch(phases(998.2, 2000, 0.001, 1e-05), fluidtwophase_error = function(e) e)
  expect_identical(bad$kind, "invalid_input")
  expect_identical(bad$field, "rho_gas")
  expect_identical(error_kind(bad$status), 1L)
  expect_identical(error_kind_name(bad$status), "invalid_input")
  expect_identical(CHISHOLM_C_TT, 20)
  expect_match(library_version(), "^[0-9]+\\.[0-9]+\\.[0-9]+")
})

test_that("input that is not one number is an R error and the session goes on", {
  p <- phases(998.2, 1.204, 0.001002, 1.81e-05)
  expect_error(homogeneous_void_fraction("a", p), "x must be one number")
  expect_error(homogeneous_void_fraction(c(0.1, 0.2), p), "x must be one number")
  expect_error(homogeneous_void_fraction(0.1, 1), "phases must be")
  expect_error(homogeneous_void_fraction(NA_real_, p), class = "fluidtwophase_error")
})

test_that("the example of r/README.md prints the shown output", {
  lines <- readLines(file.path(repository(), "r", "README.md"))
  block <- function(mark) {
    start <- which(lines == mark) + 2
    end <- start + which(lines[start:length(lines)] == "```")[1] - 2
    lines[start:end]
  }
  shown <- capture.output(eval(parse(text = block("<!-- example -->")), new.env()))
  expect_identical(shown, block("<!-- output -->"))
})
