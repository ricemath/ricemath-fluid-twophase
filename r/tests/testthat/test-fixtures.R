# Replays the fixtures of the repository: route O bound |y - o| <= k * eps * scale, and the errors.
replay <- function(file, suffix, eps) {
  path <- file.path(repository(), "tests", "fixtures", file)
  rows <- read.delim(path, comment.char = "#", colClasses = "character", quote = "")
  failures <- character()
  for (i in seq_len(nrow(rows))) {
    row <- rows[i, ]
    name <- paste0(row[["function"]], suffix)
    numbers <- vapply(strsplit(row$args, " ")[[1]], number, numeric(1), USE.NAMES = FALSE)
    y <- run(name, call_args(name, numbers))
    ok <- if (row$error != "-") {
      want <- strsplit(row$error, ":")[[1]]
      kind <- if (want[1] == "InvalidInput") "invalid_input" else "no_value"
      inherits(y, "fluidtwophase_error") && y$kind == kind &&
        (length(want) < 2 || y$field == want[2])
    } else {
      is.numeric(y) &&
        isTRUE(abs(y - number(row$o)) <= number(row$k) * eps * number(row$scale))
    }
    if (!ok) failures <- c(failures, paste(name, row$args))
  }
  list(rows = nrow(rows), failures = failures)
}

test_that("f64 calls agree with tests/fixtures/values.tsv", {
  result <- replay("values.tsv", "", 2^-52)
  expect_gt(result$rows, 3000)
  expect_identical(head(result$failures), character())
})

test_that("f32 calls agree with tests/fixtures/values_f32.tsv", {
  result <- replay("values_f32.tsv", "_f32", 2^-23)
  expect_gt(result$rows, 3000)
  expect_identical(head(result$failures), character())
})
