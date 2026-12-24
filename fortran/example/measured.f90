program measured_example
  use, intrinsic :: iso_c_binding, only: c_double, c_int32_t
  use ricemath_fluid_twophase
  use ricemath_fluid_twophase_measured
  implicit none
  type(rm_phases) :: water_air
  type(rm_measured_phases) :: water_air_m
  type(rm_measured_result) :: result
  real(c_double) :: alpha
  integer(c_int32_t) :: status

  status = rm_phases_new(998.2_c_double, 1.204_c_double, 1.002e-3_c_double, 1.81e-5_c_double, &
                         water_air)
  if (status /= RM_OK) error stop "the phases are wrong"
  water_air_m = rm_measured_phases(rm_exact(998.2_c_double), rm_exact(1.204_c_double), &
                                   rm_exact(1.002e-3_c_double), rm_exact(1.81e-5_c_double))

  ! The plain call.
  status = rm_zivi_void_fraction(0.3_c_double, water_air, alpha)
  if (status /= RM_OK) error stop "no result"
  print "(a,f6.4)", "plain: ", alpha

  ! The same name with a measured quality: 0.3 with a deviation of 0.01.
  status = rm_zivi_void_fraction(rm_measured(0.3_c_double, 0.01_c_double), water_air_m, result)
  if (status /= RM_OK) error stop "no result"
  print "(a,f6.4,a,f6.4)", "measured: ", result%value, " +/- ", result%std_dev
  print "(a,f7.4)", "slope for x: ", result%grad(1)

  ! A quality of 1 with a deviation reaches the limit of x. The result is complete and has a note.
  status = rm_zivi_void_fraction(rm_measured(1.0_c_double, 0.01_c_double), water_air_m, result)
  if (status /= RM_OK) error stop "no result"
  print "(2a)", "note: ", rm_note_text(result)
  print "(a,i0)", "input: ", rm_note_input(result)
end program measured_example
