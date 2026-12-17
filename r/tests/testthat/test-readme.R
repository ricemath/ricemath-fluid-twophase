test_that("the example of r/README.md prints the shown output", {
  lines <- readLines(file.path("..", "..", "README.md"))
  block <- function(mark) {
    start <- which(lines == mark) + 2L
    lines[start:(start + which(lines[start:length(lines)] == "```")[1L] - 2L)]
  }
  shown <- capture.output(eval(parse(text = block("<!-- example -->")), new.env()))
  expect_identical(shown, block("<!-- output -->"))
})

test_that("every help page under man/ parses and has no fault", {
  pages <- list.files(file.path("..", "..", "man"), full.names = TRUE)
  expect_gt(length(pages), 40L)
  for (page in pages) {
    expect_length(tools::checkRd(page), 0L)
  }
})
