# Uncertain arguments: one call to the C `_propagate` function, then the caller's operators.
# Plain numeric calls never reach this file. An uncertain value is an object with a numeric
# `nominal` and `std_dev`, read through the accessors that the caller's code defines (a generic
# or an S3 method, found from the calling environment) or through list elements of those names.
# An optional accessor `covariance(a, b)` supplies the correlations. No package is imported.

# The two native calls, in an environment so that a test can swap them for a recording double.
.hooks <- new.env(parent = emptyenv())
.hooks$propagate <- function(id, nominal, sigma, corr, single) {
  .Call(C_propagate, as.integer(id), nominal, sigma, corr, isTRUE(single))
}
.hooks$note_text <- function(note) .Call(C_note_text, as.integer(note))

.near_limit_kind <- 1L
.unavailable_kind <- 2L
.status_unavailable <- 6L
.phase_fields <- c("rho_liquid", "rho_gas", "mu_liquid", "mu_gas")

# Returns the accessor function `name` for `x`, or NULL when there is none.
.accessor <- function(x, name, env) {
  f <- get0(name, envir = env, mode = "function", inherits = TRUE)
  if (!is.null(f)) {
    ok <- tryCatch({ f(x); TRUE }, error = function(e) FALSE)
    if (ok) return(f)
  }
  for (cl in class(x)) {
    f <- get0(paste0(name, ".", cl), envir = env, mode = "function", inherits = TRUE)
    if (!is.null(f)) return(f)
  }
  if (is.list(x) && !is.null(x[[name]])) return(function(v, ...) v[[name]])
  NULL
}

.is_measured <- function(x, env) {
  (is.object(x) || (is.list(x) && !is.null(names(x)))) &&
    !is.null(.accessor(x, "nominal", env)) && !is.null(.accessor(x, "std_dev", env))
}

# TRUE when an argument is an uncertain object. Plain numbers return at the first test.
.any_measured <- function(values, env) {
  for (v in values) {
    if (is.object(v) || (is.list(v) && !is.null(names(v)))) {
      if (.is_measured(v, env)) return(TRUE)
      if (is.list(v) && any(vapply(v, function(e) is.object(e) && .is_measured(e, env), NA))) {
        return(TRUE)
      }
    }
  }
  FALSE
}

.type_error <- function(message) {
  stop(structure(class = c("fluidtwophase_type_error", "error", "condition"),
                 list(message = message, call = NULL)))
}

.binding_error <- function(fname, reason, status, field) {
  stop(structure(
    class = c("fluidtwophase_error", "error", "condition"),
    list(message = sprintf("%s: %s (status %d, field '%s')", fname, reason, status, field),
         call = NULL, status = status, field = field, reason = reason)))
}

# Returns a list of (label, value) pairs: a phases argument as its four fields.
.elements <- function(fname, argnames, values, env) {
  out <- list()
  for (i in seq_along(argnames)) {
    v <- values[[i]]
    name <- argnames[i]
    if (grepl("^phases", name)) {
      if (length(v) != 4L || !(is.numeric(v) || is.list(v))) {
        .type_error(sprintf("%s: argument '%s' must hold four values", fname, name))
      }
      for (j in 1:4) {
        out[[length(out) + 1L]] <- list(label = paste0(name, ".", .phase_fields[j]),
                                        value = if (is.list(v)) v[[j]] else v[[j]])
      }
    } else if (.is_measured(v, env) || (is.numeric(v) && length(v) == 1L)) {
      out[[length(out) + 1L]] <- list(label = name, value = v)
    } else {
      .type_error(sprintf(paste("%s: argument '%s' must be one number or one uncertain",
                                "object; an uncertain element in an array is not allowed"),
                          fname, name))
    }
  }
  out
}

.number <- function(fname, label, what, v) {
  if (!is.numeric(v) || length(v) != 1L) {
    .binding_error(fname, sprintf("%s of %s is not a number", what, label), 2L,
                   if (what == "std_dev") "std_dev" else label)
  }
  as.numeric(v)
}

# Row-major correlation matrix as a numeric vector, or NULL when the inputs are independent.
.correlation <- function(items, sigma, env) {
  n <- length(items)
  m <- diag(1, n)
  found <- FALSE
  for (i in seq_len(n - 1L)) {
    for (j in (i + 1L):n) {
      a <- items[[i]]
      b <- items[[j]]
      if (is.null(a) || is.null(b) || sigma[i] <= 0 || sigma[j] <= 0) next
      cov <- .accessor(a, "covariance", env)
      if (identical(a, b)) {
        rho <- 1
      } else if (!is.null(cov)) {
        rho <- as.numeric(cov(a, b)) / (sigma[i] * sigma[j])
      } else {
        next
      }
      rho <- max(-1, min(1, rho))
      if (rho != 0) found <- TRUE
      m[i, j] <- rho
      m[j, i] <- rho
    }
  }
  if (found) as.numeric(t(m)) else NULL
}

.unavailable <- function(reason) {
  structure(list(value = NA_real_, unavailable = c(value = reason)),
            class = "fluidtwophase_unavailable")
}

#' Print a result with no value
#' @param x A result of class `fluidtwophase_unavailable`.
#' @param ... Not used.
#' @return `x`, invisibly.
#' @export
print.fluidtwophase_unavailable <- function(x, ...) {
  cat("<fluidtwophase unavailable>\n")
  for (field in names(x$unavailable)) {
    cat(sprintf("  %s: NA (%s)\n", field, x$unavailable[[field]]))
  }
  invisible(x)
}

.measured <- function(fname, id, argnames, values, single, env) {
  elements <- .elements(fname, argnames, values, env)
  count <- length(elements)
  nominal <- numeric(count)
  sigma <- numeric(count)
  items <- vector("list", count)
  labels <- character(count)
  for (i in seq_len(count)) {
    e <- elements[[i]]
    labels[i] <- e$label
    if (.is_measured(e$value, env)) {
      nominal[i] <- .number(fname, e$label, "nominal", .accessor(e$value, "nominal", env)(e$value))
      sigma[i] <- .number(fname, e$label, "std_dev", .accessor(e$value, "std_dev", env)(e$value))
      items[i] <- list(e$value)
    } else {
      nominal[i] <- as.numeric(e$value)
    }
  }
  corr <- .correlation(items, sigma, env)
  r <- .hooks$propagate(id, nominal, sigma, corr, single)
  if (!r[[7L]]) {
    .type_error(sprintf("%s: this function has no uncertain form", fname))
  }
  status <- r[[1L]]
  if (status == .status_unavailable) {
    return(.unavailable(if (nzchar(r[[6L]])) r[[6L]] else "unavailable"))
  }
  if (status != 0L) .binding_error(fname, r[[6L]], status, r[[5L]])
  note <- r[[3L]]
  kind <- bitwAnd(note, 255L)
  if (kind == .unavailable_kind) return(.unavailable(.hooks$note_text(note)))
  if (kind == .near_limit_kind) {
    position <- note %/% 256L
    where <- if (position >= 1L && position <= count) labels[position] else "an input"
    warning(structure(
      class = c("fluidtwophase_near_limit", "warning", "condition"),
      list(message = sprintf("%s: input %s is at a limit or corner of its validity range",
                             fname, where),
           call = NULL, input = where)))
  }
  if (is.nan(r[[2L]])) return(.unavailable("value is not a number"))
  result <- r[[2L]]
  for (i in seq_len(count)) {
    if (!is.null(items[[i]])) {
      result <- result + r[[4L]][i] * (items[[i]] - nominal[i])
    }
  }
  result
}
