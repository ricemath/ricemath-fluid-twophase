# Turns the failure of a C call into an R error of class "fluidtwophase_error".
.rm_result <- function(value) {
  if (!is.list(value)) {
    return(value)
  }
  text <- value$kind
  if (nzchar(value$field)) text <- paste0(text, ": ", value$field)
  if (nzchar(value$reason)) text <- paste0(text, ": ", value$reason)
  stop(structure(
    class = c("fluidtwophase_error", "error", "condition"),
    c(list(message = text, call = NULL), value)
  ))
}

phases <- function(rho_liquid, rho_gas, mu_liquid, mu_gas) {
  .rm_result(.Call(r_phases_new, rho_liquid, rho_gas, mu_liquid, mu_gas))
}

phases_f32 <- function(rho_liquid, rho_gas, mu_liquid, mu_gas) {
  .rm_result(.Call(r_phases_new_f32, rho_liquid, rho_gas, mu_liquid, mu_gas))
}

error_kind <- function(code) .Call(r_error_kind, code)

error_kind_name <- function(code) .Call(r_error_kind_name, code)

library_version <- function() .Call(r_version)
