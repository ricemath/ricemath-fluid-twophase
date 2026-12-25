# Scenarios of tests/features/fluidtwophase_r.feature. Offline: the uncertain objects are test
# doubles (affine forms over independent bases); no uncertainty package is used.

.bases <- new.env()
.next_base <- local({ n <- 0L; function() { n <<- n + 1L; paste0("b", n) } })
lin <- function(nominal, std_dev = 0) {
  id <- .next_base()
  assign(id, std_dev, envir = .bases)
  structure(list(nominal = nominal, terms = `names<-`(1, id)), class = "lin")
}
.derived <- function(nominal, terms) structure(list(nominal = nominal, terms = terms), class = "lin")
nominal <- function(x, ...) UseMethod("nominal")
nominal.lin <- function(x, ...) x$nominal
std_dev <- function(x, ...) UseMethod("std_dev")
std_dev.lin <- function(x, ...) {
  sqrt(sum(vapply(names(x$terms), function(b) (x$terms[[b]] * get(b, envir = .bases))^2, 0)))
}
covariance <- function(a, b, ...) UseMethod("covariance")
covariance.lin <- function(a, b, ...) {
  shared <- intersect(names(a$terms), names(b$terms))
  sum(vapply(shared, function(k) a$terms[[k]] * b$terms[[k]] * get(k, envir = .bases)^2, 0))
}
Ops.lin <- function(e1, e2) {
  value <- function(v) if (inherits(v, "lin")) v$nominal else v
  terms <- function(v) if (inherits(v, "lin")) v$terms else numeric(0)
  combine <- function(a, b, sign) {
    out <- c(a, sign * b)
    tapply(out, names(out), sum)[unique(names(out))]
  }
  switch(.Generic,
    "+" = .derived(value(e1) + value(e2), combine(terms(e1), terms(e2), 1)),
    "-" = .derived(value(e1) - value(e2), combine(terms(e1), terms(e2), -1)),
    "*" = if (inherits(e1, "lin")) {
      .derived(value(e1) * value(e2), terms(e1) * value(e2))
    } else {
      .derived(value(e1) * value(e2), terms(e2) * value(e1))
    },
    stop("operator not supported by the test double"))
}

registerS3method("Ops", "lin", Ops.lin)

PHASES <- c(958.35, 0.5975, 2.82e-4, 1.227e-5)
bits <- function(x) paste(as.character(writeBin(x, raw(), endian = "big")), collapse = "")

reference_rows <- function() {
  path <- file.path("..", "..", "..", "tests", "data", "uncertain_reference.tsv")
  if (!file.exists(path)) skip("tests/data/uncertain_reference.tsv is not reachable")
  lines <- readLines(path)
  lines <- lines[!grepl("^#", lines) & nzchar(lines)]
  rows <- list()
  for (l in lines) {
    cells <- strsplit(l, "\t", fixed = TRUE)[[1L]]
    n <- as.integer(cells[2L])
    if (!(cells[1L] %in% names(fluidtwophase:::.spec))) next
    nums <- as.numeric(cells[-(1:2)])
    rows[[length(rows) + 1L]] <- list(name = cells[1L], values = nums[1:n], value = nums[n + 1L],
                                      derivatives = nums[(n + 2L):(2L * n + 1L)])
  }
  rows
}
no_measured_form <- character(0)

# Groups the flat inputs of a function into its arguments (a phases argument is four fields).
call_with <- function(name, flat, ...) {
  spec <- fluidtwophase:::.spec[[name]]
  args <- list()
  at <- 1L
  for (a in spec) {
    if (grepl("^phases", a)) {
      p <- flat[at:(at + 3L)]
      args[[length(args) + 1L]] <- if (any(vapply(p, is.object, NA))) {
        do.call(fluidtwophase::phases, p)
      } else {
        unlist(p)
      }
      at <- at + 4L
    } else {
      args[[length(args) + 1L]] <- flat[[at]]
      at <- at + 1L
    }
  }
  do.call(getExportedValue("fluidtwophase", name), c(args, list(...)))
}


test_that("Unchanged plain R calls", {
  rows <- reference_rows()
  expect_gt(length(rows), 20L)
  for (r in rows) {
    plain <- call_with(r$name, as.list(r$values))
    again <- call_with(r$name, as.list(r$values))
    expect_true(is.numeric(plain) && length(plain) == 1L && !is.object(plain), info = r$name)
    expect_identical(bits(plain), bits(again), info = r$name)
    expect_equal(plain, r$value, tolerance = 1e-9, info = r$name)
  }
  for (name in names(fluidtwophase:::.spec)) {
    expect_identical(names(formals(getExportedValue("fluidtwophase", name))),
                     c(fluidtwophase:::.spec[[name]], "single"))
  }
  expect_error(zivi_void_fraction("a", PHASES), "must be a numeric vector of length 1")
  imports <- utils::packageDescription("fluidtwophase")$Imports
  expect_true(is.null(imports) || is.na(imports))
})

test_that("R measured arguments", {
  rows <- reference_rows()
  checked <- 0L
  for (r in rows) {
    if (r$name %in% no_measured_form) next
    sigma <- 0.01 * abs(r$values) + 1e-3
    flat <- Map(function(v, s) lin(v, s), r$values, sigma)
    plain <- call_with(r$name, as.list(r$values))
    result <- suppressWarnings(call_with(r$name, flat))
    if (inherits(result, "fluidtwophase_unavailable")) next
    expect_s3_class(result, "lin")
    expect_identical(bits(nominal(result)), bits(plain), info = r$name)
    expected <- sqrt(sum((r$derivatives * sigma)^2))
    expect_equal(std_dev(result), expected, tolerance = 1e-6, info = r$name)
    zero <- suppressWarnings(call_with(r$name, Map(function(v) lin(v, 0), r$values)))
    expect_identical(bits(nominal(zero)), bits(plain), info = r$name)
    expect_equal(std_dev(zero), 0, info = r$name)
    checked <- checked + 1L
  }
  expect_gt(checked, 20L)
  mixed <- martinelli_parameter(lin(100, 5), 400)
  expect_equal(nominal(mixed), 0.5)
  expect_gt(std_dev(mixed), 0)
})

test_that("R shared input cancellation", {
  seen <- list()
  hooks <- fluidtwophase:::.hooks
  original <- hooks$propagate
  hooks$propagate <- function(id, nominal, sigma, corr, single) {
    r <- original(id, nominal, sigma, corr, single)
    seen[[length(seen) + 1L]] <<- list(corr = corr, grad = r[[4L]])
    r
  }
  on.exit(hooks$propagate <- original)
  x <- lin(0.2, 0.01)
  first <- zivi_void_fraction(x, PHASES)
  second <- zivi_void_fraction(x, PHASES)
  expect_equal(std_dev(first - second), 0)
  other <- smith_void_fraction(x, PHASES)
  expect_null(seen[[3L]]$corr)
  combined <- abs(seen[[1L]]$grad[1L] - seen[[3L]]$grad[1L]) * 0.01
  expect_equal(std_dev(first - other), combined, tolerance = 1e-9)
  shared <- lin(100, 5)
  martinelli_parameter(shared, shared * 2)
  expect_equal(seen[[length(seen)]]$corr, c(1, 1, 1, 1), tolerance = 1e-12)
  martinelli_parameter(lin(100, 5), lin(100, 5))
  expect_null(seen[[length(seen)]]$corr)
})

test_that("R binding errors", {
  klass <- function(expr) tryCatch(expr, error = function(e) e)
  for (s in c(-1, NaN)) {
    e <- klass(zivi_void_fraction(structure(list(nominal = 0.3, std_dev = s), class = "fixed"), PHASES))
    expect_s3_class(e, "fluidtwophase_error")
    expect_match(conditionMessage(e), "std_dev")
  }
  e <- klass(zivi_void_fraction(lin(5, 0.1), PHASES))
  expect_s3_class(e, "fluidtwophase_error")
  expect_match(conditionMessage(e), "x")
  e <- klass(zivi_void_fraction(structure(list(nominal = "a", std_dev = 0.1), class = "bad"),
                                PHASES))
  expect_s3_class(e, "fluidtwophase_error")
  expect_match(conditionMessage(e), "nominal of x")
  e <- klass(zivi_void_fraction(0.3, phases(lin(-1, 0.1), 1.2, 1e-3, 1e-5)))
  expect_s3_class(e, "fluidtwophase_error")
  expect_match(conditionMessage(e), "rho_liquid")
  for (f in c("homogeneous_density", "homogeneous_void_fraction", "mcadams_viscosity",
              "lockhart_martinelli_xtt")) {
    e <- klass(getExportedValue("fluidtwophase", f)(lin(1.5, 0.01), PHASES))
    expect_s3_class(e, "fluidtwophase_error")
    expect_match(conditionMessage(e), "x", info = f)
  }
  e <- klass(slip_void_fraction(lin(0.3, 0.01), PHASES, lin(-1, 0.1)))
  expect_s3_class(e, "fluidtwophase_error")
  expect_match(conditionMessage(e), "slip")
  expect_s3_class(klass(zivi_void_fraction(list(lin(0.3, 0.01), 0.4), PHASES)),
                  "fluidtwophase_type_error")
  expect_s3_class(klass(zivi_void_fraction(c(0.3, 0.4), PHASES)), "error")
})

test_that("R limit and corner warnings", {
  w <- NULL
  result <- withCallingHandlers(
    zivi_void_fraction(lin(0, 0.01), PHASES),
    fluidtwophase_near_limit = function(c) { w <<- c; invokeRestart("muffleWarning") })
  expect_s3_class(w, "warning")
  expect_match(conditionMessage(w), "input x")
  expect_equal(nominal(result), zivi_void_fraction(0, PHASES))
  expect_gt(std_dev(result), 0)
})

test_that("R unavailable outputs", {
  hooks <- fluidtwophase:::.hooks
  original <- hooks$propagate
  on.exit(hooks$propagate <- original)
  hooks$propagate <- function(id, nominal, sigma, corr, single) {
    r <- original(id, nominal, sigma, corr, single)
    r[[3L]] <- 2L + 256L
    r
  }
  result <- zivi_void_fraction(lin(0.3, 0.01), PHASES)
  expect_s3_class(result, "fluidtwophase_unavailable")
  expect_true(is.na(result$value))
  expect_true(nzchar(result$unavailable[["value"]]))
  expect_output(print(result), "unavailable")
  hooks$propagate <- function(id, nominal, sigma, corr, single) {
    r <- original(id, nominal, sigma, corr, single)
    r[[1L]] <- 6L
    r[[6L]] <- "jump"
    r
  }
  result <- zivi_void_fraction(lin(0.3, 0.01), PHASES)
  expect_identical(result$unavailable, c(value = "jump"))
})
