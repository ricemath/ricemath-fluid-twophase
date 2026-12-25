#' Phase properties
#'
#' Collects the four phase properties that most functions take.
#'
#' @param rho_liquid,rho_gas Densities of the liquid and the gas.
#' @param mu_liquid,mu_gas Dynamic viscosities of the liquid and the gas.
#' @return A named numeric vector of length 4. Use consistent units (for example SI).
#' @export
phases <- function(rho_liquid, rho_gas, mu_liquid, mu_gas) {
  if (is.object(rho_liquid) || is.object(rho_gas) || is.object(mu_liquid) || is.object(mu_gas)) {
    return(list(rho_liquid = rho_liquid, rho_gas = rho_gas, mu_liquid = mu_liquid,
                mu_gas = mu_gas))
  }
  c(rho_liquid = rho_liquid, rho_gas = rho_gas, mu_liquid = mu_liquid, mu_gas = mu_gas)
}

# Argument names of each function, in the order of the C header. "phases" and the names that
# start with "phases_" stand for a group of four reals. The order of this list is the function
# number of the C wrapper table; the test file compares it with that table.
.spec <- list(
  homogeneous_void_fraction = c("x", "phases"),
  homogeneous_density = c("x", "phases"),
  mcadams_viscosity = c("x", "phases"),
  lockhart_martinelli_xtt = c("x", "phases"),
  slip_void_fraction = c("x", "phases", "slip"),
  zivi_void_fraction = c("x", "phases"),
  chisholm_void_fraction = c("x", "phases"),
  smith_void_fraction = c("x", "phases"),
  armand_void_fraction = c("x", "phases"),
  lockhart_martinelli_void_fraction = c("x", "phases"),
  martinelli_parameter = c("dp_liquid", "dp_gas"),
  chisholm_liquid_multiplier = c("martinelli", "c"),
  chisholm_gas_multiplier = c("martinelli", "c"),
  lockhart_martinelli_gradient = c("dp_liquid", "dp_gas", "c"),
  equilibrium_quality = c("enthalpy", "h_liquid", "h_gas"),
  two_phase_froude_number = c("mass_flux", "density", "diameter", "g"),
  two_phase_weber_number = c("mass_flux", "density", "diameter", "sigma"),
  friction_gradient = c("darcy_f", "mass_flux", "diameter", "density"),
  muller_steinhagen_heck_gradient = c("x", "dp_liquid_only", "dp_gas_only"),
  superficial_gas_velocity = c("x", "phases", "mass_flux"),
  superficial_liquid_velocity = c("x", "phases", "mass_flux"),
  slip_quality = c("alpha", "phases", "slip"),
  slip_ratio = c("x", "alpha", "phases"),
  friedel_multiplier = c("x", "phases", "sigma", "mass_flux", "diameter",
                         "f_liquid_only", "f_gas_only", "g"),
  void_weighted_density = c("alpha", "phases"),
  momentum_density = c("x", "alpha", "phases"),
  hydrostatic_gradient = c("alpha", "phases", "g", "sin_angle"),
  gas_velocity = c("x", "alpha", "phases", "mass_flux"),
  liquid_velocity = c("x", "alpha", "phases", "mass_flux"),
  drift_flux_void_fraction = c("x", "phases", "mass_flux", "c0", "drift_velocity"),
  rouhani_axelsson_void_fraction = c("x", "phases", "sigma", "mass_flux", "g"),
  chisholm_b_coefficient = c("gamma", "mass_flux"),
  chisholm_b_multiplier = c("x", "dp_liquid_only", "dp_gas_only", "mass_flux"),
  chisholm_b_gradient = c("x", "dp_liquid_only", "dp_gas_only", "mass_flux"),
  drift_flux_quality = c("alpha", "phases", "mass_flux", "c0", "drift_velocity"),
  total_superficial_velocity = c("x", "phases", "mass_flux"),
  fauske_void_fraction = c("x", "phases"),
  huq_loth_void_fraction = c("x", "phases"),
  baroczy_void_fraction = c("x", "phases"),
  gronnerud_multiplier = c("x", "phases", "mass_flux", "diameter", "g"),
  gronnerud_gradient = c("x", "phases", "dp_liquid_only", "mass_flux", "diameter", "g"),
  gregory_scott_void_fraction = c("x", "phases"),
  nicklin_wilkes_davidson_void_fraction = c("x", "phases", "mass_flux", "diameter", "g"),
  dix_void_fraction = c("x", "phases", "sigma", "mass_flux", "g"),
  rouhani_axelsson_2_void_fraction = c("x", "phases", "sigma", "mass_flux", "diameter", "g"),
  acceleration_pressure_change = c("mass_flux", "x_in", "alpha_in", "phases_in",
                                   "x_out", "alpha_out", "phases_out"),
  homogeneous_acceleration_pressure_change = c("mass_flux", "x_in", "phases_in",
                                               "x_out", "phases_out"),
  thom_void_fraction = c("x", "gamma"),
  thom_boiling_superheat = c("heat_flux", "pressure"),
  cooper_pool_boiling_htc = c("p_r", "roughness_um", "molar_mass", "heat_flux"),
  chen_enhancement_factor = c("x_tt"),
  chen_suppression_factor = c("re_tp"),
  nusselt_vertical_condensation_htc = c("rho_liquid", "rho_gas", "mu_liquid", "k_liquid", "h_fg", "g", "length", "delta_t"),
  shah_condensation_htc = c("h_liquid", "x", "p_r"),
  critical_pressure_ratio_leung = c("w"),
  critical_mass_flux_leung = c("w", "p0", "rho0"),
  critical_slip_ratio_fauske = c("rho_liquid", "rho_gas"),
  critical_slip_ratio_moody = c("rho_liquid", "rho_gas"),
  fitting_multiplier_homogeneous = c("x", "rho_liquid", "rho_gas"),
  fitting_multiplier_chisholm = c("x", "rho_liquid", "rho_gas", "b")
)

# Turns the R arguments into the flat real vector of the C wrapper. A bad shape is an R error.
.flatten <- function(fname, argnames, values) {
  out <- numeric(0)
  for (i in seq_along(argnames)) {
    v <- values[[i]]
    want <- if (grepl("^phases", argnames[i])) 4L else 1L
    if (!is.numeric(v) || length(v) != want) {
      stop(sprintf("%s: argument '%s' must be a numeric vector of length %d",
                   fname, argnames[i], want), call. = FALSE)
    }
    out <- c(out, as.numeric(v))
  }
  out
}

#' Call one function and return the status, without raising an error
#'
#' @param id Zero-based function number in the order of the C table.
#' @param args Flat numeric vector (a phases group is four reals).
#' @param single Use the single-precision entry point.
#' @return A list with `status`, `value`, `field` and `reason`.
#' @keywords internal
.rm_call <- function(id, args, single = FALSE) {
  r <- .Call(C_call, as.integer(id), as.numeric(args), isTRUE(single))
  list(status = r[[1L]], value = r[[2L]], field = r[[3L]], reason = r[[4L]])
}

#' Version of the C library
#' @return A character string.
#' @export
fluidtwophase_version <- function() .Call(C_version)

#' Name of the error kind of a status code
#' @param status Integer status of the C library.
#' @return A character string.
#' @export
fluidtwophase_error_kind <- function(status) {
  .Call(C_error_kind_name, as.integer(status))
}

.make_function <- function(fname, id, argnames) {
  f <- function() NULL
  formals(f) <- c(`names<-`(rep(list(quote(expr = )), length(argnames)), argnames),
                  list(single = FALSE))
  body(f) <- bquote({
    values <- mget(.(argnames), environment())
    if (.any_measured(values, parent.frame())) {
      return(.measured(.(fname), .(id), .(argnames), values, single, parent.frame()))
    }
    r <- .rm_call(.(id), .flatten(.(fname), .(argnames), values), single)
    if (r$status != 0L) {
      stop(structure(
        class = c("fluidtwophase_error", "error", "condition"),
        list(message = sprintf("%s: %s (status %d, field '%s')", .(fname),
                               r$reason, r$status, r$field),
             call = NULL, status = r$status, field = r$field, reason = r$reason)))
    }
    r$value
  })
  environment(f) <- environment(.flatten)
  f
}

for (.i in seq_along(.spec)) {
  assign(names(.spec)[.i], .make_function(names(.spec)[.i], .i - 1L, .spec[[.i]]))
}
rm(.i)

#' Names of all functions in the order of the C table
#' @return A character vector.
#' @keywords internal
.function_names <- function() .Call(C_names)
