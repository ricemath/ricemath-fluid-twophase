# Each calculation of the C header, called from R, against the output of tests/c_reference.c.
test_that("each function of the header gives the C result and C errors become R errors", {
  path <- Sys.getenv("RICEMATH_C_REFERENCE")
  skip_if(!nzchar(path), "RICEMATH_C_REFERENCE is not set")
  rows <- read.delim(path, header = FALSE, colClasses = "character", quote = "",
                     col.names = c("name", "args", "status", "value", "field"))
  header <- readLines(file.path(repository(), "capi", "include", "ricemath_fluidtwophase.h"))
  pattern <- "^int32_t rm_fluidtwophase_(\\w+)\\(.*\\*out, .*"
  declared <- sub(pattern, "\\1", grep(pattern, header, value = TRUE))
  declared <- declared[!startsWith(declared, "phases_new")]
  expect_setequal(rows$name, declared)
  errors <- 0
  for (i in seq_len(nrow(rows))) {
    row <- rows[i, ]
    numbers <- vapply(strsplit(row$args, " ")[[1]], number, numeric(1), USE.NAMES = FALSE)
    y <- run(row$name, call_args(row$name, numbers))
    if (row$status == "0") {
      expect_identical(y, as.numeric(row$value), info = paste(row$name, row$args))
    } else {
      errors <- errors + 1
      expect_s3_class(y, "fluidtwophase_error")
      expect_identical(y$status, as.integer(row$status), info = row$name)
      expect_identical(y$field, row$field, info = row$name)
    }
  }
  expect_gte(errors, length(declared))
})
