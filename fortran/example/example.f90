program example
  use, intrinsic :: iso_c_binding, only: c_double, c_int32_t
  use ricemath_fluid_twophase
  implicit none
  type(rm_phases) :: water_air
  type(rm_error_detail) :: detail
  real(c_double) :: alpha
  integer(c_int32_t) :: status

  ! Density (kg/m3) and viscosity (Pa s) of water and air.
  status = rm_phases_new(998.2_c_double, 1.204_c_double, 1.002e-3_c_double, 1.81e-5_c_double, &
                         water_air)
  if (status /= RM_OK) error stop "the phases are wrong"

  ! 1 percent of the mass is air. How much of the pipe does the air fill?
  status = rm_homogeneous_void_fraction(0.01_c_double, water_air, alpha)
  if (status /= RM_OK) error stop "no result"
  print "(a,f6.4)", "void fraction: ", alpha

  ! A quality above 1 is wrong. The program gets a status and goes on.
  status = rm_homogeneous_void_fraction(2.0_c_double, water_air, alpha, detail)
  print "(a,i0)", "status: ", status
  print "(2a)", "kind: ", rm_error_kind_name(status)
  print "(2a)", "wrong input: ", rm_detail_text(detail%field)
  print "(2a)", "reason: ", rm_detail_text(detail%reason)
end program example
