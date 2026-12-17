\name{fluidtwophase-package}
\alias{fluidtwophase-package}
\alias{fluidtwophase}
\alias{phases}
\alias{fluidtwophase_version}
\alias{fluidtwophase_error_kind}
\title{Two-phase flow correlations from the ricemath C library}
\description{
Each function calls the C library. Names and arguments follow the header
\code{ricemath_fluidtwophase.h}. A rejected input stops with an error of class
\code{fluidtwophase_error}.
}
\usage{
phases(rho_liquid, rho_gas, mu_liquid, mu_gas)
fluidtwophase_version()
fluidtwophase_error_kind(status)
}
\arguments{
\item{rho_liquid, rho_gas}{Densities of the liquid and the gas.}
\item{mu_liquid, mu_gas}{Dynamic viscosities of the liquid and the gas.}
\item{status}{Integer status of the C library.}
}
\value{
\code{phases} gives a numeric vector of length 4. \code{fluidtwophase_version} and
\code{fluidtwophase_error_kind} give a character string.
}
\examples{
p <- phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
homogeneous_void_fraction(0.1, p)
}
