library(ricemathfluidtwophase)

repository <- function() {
  root <- Sys.getenv("RICEMATH_REPO")
  if (nzchar(root)) root else file.path("..", "..", "..")
}

# The inputs of a row, as the arguments of the R function: a phases argument takes four numbers.
call_args <- function(name, numbers) {
  names <- names(formals(get(name, envir = asNamespace("ricemathfluidtwophase"))))
  out <- list()
  at <- 1
  for (arg in names) {
    if (startsWith(arg, "phases")) {
      four <- numbers[at:(at + 3)]
      out[[arg]] <- setNames(four, c("rho_liquid", "rho_gas", "mu_liquid", "mu_gas"))
      at <- at + 4
    } else {
      out[[arg]] <- numbers[at]
      at <- at + 1
    }
  }
  stopifnot(at == length(numbers) + 1)
  out
}

run <- function(name, args) {
  tryCatch(do.call(name, args), fluidtwophase_error = function(e) e)
}

number <- function(text) {
  table <- c(nan = NaN, inf = Inf, "-inf" = -Inf)
  if (text %in% names(table)) table[[text]] else as.numeric(text)
}
