! Checks what the replay does not: rm_phases_new, the optional detail, names, texts and constants.
! A wrong input must give a status and must not stop the program.
program api
  use, intrinsic :: iso_c_binding
  use ricemath_fluid_twophase
  implicit none
  integer :: failures

  failures = 0
  call test_phases()
  call test_errors()
  call test_names()
  call test_expansion()
  if (failures > 0) then
    print "(a,i0,a)", "api: ", failures, " checks failed"
    error stop 1
  end if
  print "(a)", "api: all checks passed"

contains

  subroutine check(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (ok) return
    failures = failures + 1
    print "(2a)", "FAIL: ", what
  end subroutine check

  subroutine test_phases()
    type(rm_phases) :: water_air
    type(rm_phases_f32) :: small
    type(rm_error_detail) :: detail
    integer(c_int32_t) :: status

    status = rm_phases_new(998.2_c_double, 1.204_c_double, 1.002e-3_c_double, 1.81e-5_c_double, water_air)
    call check(status == RM_OK, "phases are accepted")
    call check(abs(water_air%rho_liquid - 998.2_c_double) < 1.0e-9_c_double, "rho_liquid is stored")
    call check(abs(water_air%rho_gas - 1.204_c_double) < 1.0e-12_c_double, "rho_gas is stored")
    call check(abs(water_air%mu_liquid - 1.002e-3_c_double) < 1.0e-15_c_double, "mu_liquid is stored")
    call check(abs(water_air%mu_gas - 1.81e-5_c_double) < 1.0e-17_c_double, "mu_gas is stored")
    status = rm_phases_new(998.2_c_float, 1.204_c_float, 1.002e-3_c_float, 1.81e-5_c_float, small)
    call check(status == RM_OK, "32-bit phases are accepted")
    call check(abs(small%mu_gas - 1.81e-5_c_float) < 1.0e-10_c_float, "32-bit mu_gas is stored")

    ! The gas may not be denser than the liquid: input 2 is wrong, and the old value stays.
    status = rm_phases_new(1.0_c_double, 2.0_c_double, 1.0e-3_c_double, 1.0e-5_c_double, water_air, detail)
    call check(status == RM_INVALID_INPUT + 256 * 2, "a dense gas is rejected at position 2")
    call check(rm_detail_text(detail%field) == "rho_gas", "the detail names rho_gas")
    call check(len(rm_detail_text(detail%reason)) > 0, "the detail gives a reason")
    call check(water_air%rho_liquid > 998.0_c_double, "a failed call leaves the phases unchanged")
  end subroutine test_phases

  subroutine test_errors()
    type(rm_phases) :: water_air, empty
    type(rm_error_detail) :: detail
    integer(c_int32_t) :: status
    real(c_double) :: out, nan

    status = rm_phases_new(998.2_c_double, 1.204_c_double, 1.002e-3_c_double, 1.81e-5_c_double, water_air)
    out = -7
    status = rm_homogeneous_void_fraction(2.0_c_double, water_air, out)
    call check(rm_error_kind(status) == RM_INVALID_INPUT, "a quality of 2 is rejected without a detail")
    call check(out < -6, "a failed call leaves the result unchanged")
    nan = transfer(int(z"7FF8000000000000", c_int64_t), nan)
    status = rm_zivi_void_fraction(nan, water_air, out, detail)
    call check(rm_detail_text(detail%field) == "x", "a quality that is not a number is rejected")
    status = rm_lockhart_martinelli_xtt(0.0_c_double, water_air, out, detail)
    call check(rm_error_kind(status) == RM_NO_VALUE, "a quality of 0 has no Martinelli parameter")
    status = rm_zivi_void_fraction(0.5_c_double, empty, out, detail)
    call check(rm_error_kind(status) == RM_INVALID_INPUT, "phases that were never set are rejected")
    status = rm_zivi_void_fraction(0.5_c_double, water_air, out, detail)
    call check(status == RM_OK .and. detail%code == 0, "a good call after an error clears the detail")
  end subroutine test_errors

  subroutine test_names()
    character(kind=c_char) :: full(3)
    real(c_double) :: out
    integer(c_int32_t) :: status
    full = ["a", "b", "c"]
    call check(rm_detail_text(full) == "abc", "a text that fills its field is read whole")
    call check(rm_error_kind_name(RM_INVALID_INPUT + 256) == "invalid_input", "name of kind 1")
    call check(rm_error_kind_name(RM_NO_VALUE) == "no_value", "name of kind 2")
    call check(len(rm_version()) > 0, "the version is not empty")
    ! With a Martinelli parameter of 1 the multiplier is 1 + C + 1.
    status = rm_chisholm_liquid_multiplier(1.0_c_double, RM_CHISHOLM_C_TT, out)
    call check(status == RM_OK .and. abs(out - 22) < 1.0e-12_c_double, "the constant C is 20")
  end subroutine test_names

  subroutine test_expansion()
    integer(c_int32_t) :: status
    real(c_double) :: out
    real(c_float) :: out32
    status = rm_thom_void_fraction(0.5_c_double, 1.0_c_double, out)
    call check(status == RM_OK, "thom_void_fraction c_double")
    status = rm_thom_void_fraction(0.5_c_float, 1.0_c_float, out32)
    call check(status == RM_OK, "thom_void_fraction c_float")
    status = rm_thom_boiling_superheat(0.0_c_double, 1e6_c_double, out)
    call check(status == RM_OK, "thom_boiling_superheat c_double")
    status = rm_thom_boiling_superheat(0.0_c_float, 1e6_c_float, out32)
    call check(status == RM_OK, "thom_boiling_superheat c_float")
    status = rm_cooper_pool_boiling_htc(0.1_c_double, 1.0_c_double, 18.015_c_double, 5e4_c_double, out)
    call check(status == RM_OK, "cooper_pool_boiling_htc c_double")
    status = rm_cooper_pool_boiling_htc(0.1_c_float, 1.0_c_float, 18.015_c_float, 5e4_c_float, out32)
    call check(status == RM_OK, "cooper_pool_boiling_htc c_float")
    status = rm_chen_enhancement_factor(25.0_c_double, out)
    call check(status == RM_OK, "chen_enhancement_factor c_double")
    status = rm_chen_enhancement_factor(25.0_c_float, out32)
    call check(status == RM_OK, "chen_enhancement_factor c_float")
    status = rm_chen_suppression_factor(0.0_c_double, out)
    call check(status == RM_OK, "chen_suppression_factor c_double")
    status = rm_chen_suppression_factor(0.0_c_float, out32)
    call check(status == RM_OK, "chen_suppression_factor c_float")
    status = rm_nusselt_vertical_condensation_htc(958.35_c_double, 0.5975_c_double, &
        2.82e-4_c_double, 0.679_c_double, 2.257e6_c_double, 9.80665_c_double, 1.0_c_double, &
        10.0_c_double, out)
    call check(status == RM_OK, "nusselt_vertical_condensation_htc c_double")
    status = rm_nusselt_vertical_condensation_htc(958.35_c_float, 0.5975_c_float, 2.82e-4_c_float, &
        0.679_c_float, 2.257e6_c_float, 9.80665_c_float, 1.0_c_float, 10.0_c_float, out32)
    call check(status == RM_OK, "nusselt_vertical_condensation_htc c_float")
    status = rm_shah_condensation_htc(500.0_c_double, 0.0_c_double, 0.2_c_double, out)
    call check(status == RM_OK, "shah_condensation_htc c_double")
    status = rm_shah_condensation_htc(500.0_c_float, 0.0_c_float, 0.2_c_float, out32)
    call check(status == RM_OK, "shah_condensation_htc c_float")
    status = rm_critical_pressure_ratio_leung(1.0_c_double, out)
    call check(status == RM_OK, "critical_pressure_ratio_leung c_double")
    status = rm_critical_pressure_ratio_leung(1.0_c_float, out32)
    call check(status == RM_OK, "critical_pressure_ratio_leung c_float")
    status = rm_critical_mass_flux_leung(1.0_c_double, 1e6_c_double, 800.0_c_double, out)
    call check(status == RM_OK, "critical_mass_flux_leung c_double")
    status = rm_critical_mass_flux_leung(1.0_c_float, 1e6_c_float, 800.0_c_float, out32)
    call check(status == RM_OK, "critical_mass_flux_leung c_float")
    status = rm_critical_slip_ratio_fauske(1000.0_c_double, 10.0_c_double, out)
    call check(status == RM_OK, "critical_slip_ratio_fauske c_double")
    status = rm_critical_slip_ratio_fauske(1000.0_c_float, 10.0_c_float, out32)
    call check(status == RM_OK, "critical_slip_ratio_fauske c_float")
    status = rm_critical_slip_ratio_moody(1.0_c_double, 1.0_c_double, out)
    call check(status == RM_OK, "critical_slip_ratio_moody c_double")
    status = rm_critical_slip_ratio_moody(1.0_c_float, 1.0_c_float, out32)
    call check(status == RM_OK, "critical_slip_ratio_moody c_float")
    status = rm_fitting_multiplier_homogeneous(0.0_c_double, 1000.0_c_double, 1.0_c_double, out)
    call check(status == RM_OK, "fitting_multiplier_homogeneous c_double")
    status = rm_fitting_multiplier_homogeneous(0.0_c_float, 1000.0_c_float, 1.0_c_float, out32)
    call check(status == RM_OK, "fitting_multiplier_homogeneous c_float")
    status = rm_fitting_multiplier_chisholm(1.0_c_double, 1000.0_c_double, 1.0_c_double, &
        5.0_c_double, out)
    call check(status == RM_OK, "fitting_multiplier_chisholm c_double")
    status = rm_fitting_multiplier_chisholm(1.0_c_float, 1000.0_c_float, 1.0_c_float, 5.0_c_float, out32)
    call check(status == RM_OK, "fitting_multiplier_chisholm c_float")
  end subroutine test_expansion

end program api
