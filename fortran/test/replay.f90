! Replays every row of the results file (environment variable RICEMATH_FLUID_TWOPHASE_RESULTS, made
! from the test data of the repository) and compares status, result bits and the name of the wrong
! input. Columns: R, precision, function number, label, input bits, result bits, status, field.
program replay
  use, intrinsic :: iso_c_binding
  use ricemath_fluid_twophase
  implicit none

  integer, parameter :: functions = 60
  ! Count of input numbers of each function; a phases argument is four numbers.
  integer, parameter :: inputs(0:functions - 1) = [ &
    5, 5, 5, 5, 6, 5, 5, 5, 5, 5, 2, 2, 2, 3, 3, 4, 4, 4, 3, 6, &
    6, 6, 6, 11, 5, 6, 7, 7, 7, 8, 8, 2, 4, 4, 8, 6, 5, 5, 5, 8, &
    9, 5, 8, 8, 9, 13, 11, &
    2, 2, 4, 1, 1, 8, 3, 1, 3, 2, 2, 3, 4]
  real(c_double), parameter :: untouched = -12345.0_c_double
  character(len=4096) :: line, path
  character(len=20) :: ending
  integer :: unit, ios, rows, failures, seen(0:functions - 1, 2)

  rows = 0
  failures = 0
  seen = 0
  ending = ""
  call get_environment_variable("RICEMATH_FLUID_TWOPHASE_RESULTS", path, status=ios)
  if (ios /= 0) error stop "RICEMATH_FLUID_TWOPHASE_RESULTS is not set"
  open (newunit=unit, file=trim(path), status="old", action="read", iostat=ios)
  if (ios /= 0) error stop "cannot open the results file"
  do
    read (unit, "(a)", iostat=ios) line
    if (ios /= 0) exit
    if (line(1:2) == "R" // achar(9)) then
      rows = rows + 1
      call check_row(trim(line))
    else
      ending = line(1:len(ending))
    end if
  end do
  close (unit)
  write (line, "(a,i0)") "END ", rows
  if (ending /= line(1:len(ending))) call fail("the results file is not complete")
  if (any(seen == 0)) call fail("a function has no row")
  print "(a,i0,a,i0,a)", "replay: ", rows, " rows, ", failures, " failures"
  if (failures /= 0) error stop 1

contains

  subroutine fail(text)
    character(len=*), intent(in) :: text
    failures = failures + 1
    if (failures <= 10) print "(2a)", "FAIL: ", text
  end subroutine fail

  ! Field k (from 1) of the text, split at the separator.
  function field(text, separator, k) result(part)
    character(len=*), intent(in) :: text
    character(len=1), intent(in) :: separator
    integer, intent(in) :: k
    character(len=:), allocatable :: part
    integer :: first, i, width
    first = 1
    do i = 1, k - 1
      width = index(text(first:), separator)
      if (width == 0) then
        part = ""
        return
      end if
      first = first + width
    end do
    width = index(text(first:), separator)
    if (width == 0) width = len(text) - first + 2
    part = text(first:first + width - 2)
  end function field

  subroutine check_row(row)
    character(len=*), intent(in) :: row
    character(len=:), allocatable :: label, bits, want_field
    type(rm_error_detail) :: detail
    integer(c_int64_t) :: raw(16), want
    integer(c_int32_t) :: status
    integer :: id, n, i, precision, want_status
    real(c_double) :: x(16), out
    real(c_float) :: out32

    label = field(row, achar(9), 2) // " " // field(row, achar(9), 4)
    read (row(index(row, achar(9), .false.) + 5:), *) id
    if (id < 0 .or. id >= functions) then
      call fail(label // ": unknown function")
      return
    end if
    bits = field(row, achar(9), 5)
    n = inputs(id)
    if (len(bits) /= 17 * n - 1) then
      call fail(label // ": wrong count of inputs")
      return
    end if
    x = 0
    read (bits, "(*(z16,1x))") raw(1:n)
    do i = 1, n
      x(i) = transfer(raw(i), x(i))
    end do
    bits = field(row, achar(9), 7)
    read (bits, *) want_status

    if (field(row, achar(9), 2) == "f32") then
      precision = 2
      out32 = real(untouched, c_float)
      status = call32(id, real(x, c_float), out32, detail)
      out = real(out32, c_double)
    else
      precision = 1
      out = untouched
      status = call64(id, x, out, detail)
    end if
    seen(id, precision) = seen(id, precision) + 1

    if (status /= want_status) call fail(label // ": status differs")
    want_field = field(row, achar(9), 8)
    if (want_field == "-") want_field = ""
    if (rm_detail_text(detail%field) /= want_field) call fail(label // ": field differs")
    if (want_status == 0) then
      bits = field(row, achar(9), 6)
      read (bits, "(z16)") want
    else
      want = transfer(untouched, want)
    end if
    if (transfer(out, want) /= want) call fail(label // ": result bits differ")
  end subroutine check_row

  type(rm_phases) function p64(x, i)
    real(c_double), intent(in) :: x(:)
    integer, intent(in) :: i
    p64 = rm_phases(x(i), x(i + 1), x(i + 2), x(i + 3))
  end function p64

  ! Function number `id` of the results file at the inputs x.
  integer(c_int32_t) function call64(id, x, out, detail) result(status)
    integer, intent(in) :: id
    real(c_double), intent(in) :: x(:)
    real(c_double), intent(inout) :: out
    type(rm_error_detail), intent(out) :: detail
    select case (id)
    case (0)
      status = rm_homogeneous_void_fraction(x(1), p64(x, 2), out, detail)
    case (1)
      status = rm_homogeneous_density(x(1), p64(x, 2), out, detail)
    case (2)
      status = rm_mcadams_viscosity(x(1), p64(x, 2), out, detail)
    case (3)
      status = rm_lockhart_martinelli_xtt(x(1), p64(x, 2), out, detail)
    case (4)
      status = rm_slip_void_fraction(x(1), p64(x, 2), x(6), out, detail)
    case (5)
      status = rm_zivi_void_fraction(x(1), p64(x, 2), out, detail)
    case (6)
      status = rm_chisholm_void_fraction(x(1), p64(x, 2), out, detail)
    case (7)
      status = rm_smith_void_fraction(x(1), p64(x, 2), out, detail)
    case (8)
      status = rm_armand_void_fraction(x(1), p64(x, 2), out, detail)
    case (9)
      status = rm_lockhart_martinelli_void_fraction(x(1), p64(x, 2), out, detail)
    case (10)
      status = rm_martinelli_parameter(x(1), x(2), out, detail)
    case (11)
      status = rm_chisholm_liquid_multiplier(x(1), x(2), out, detail)
    case (12)
      status = rm_chisholm_gas_multiplier(x(1), x(2), out, detail)
    case (13)
      status = rm_lockhart_martinelli_gradient(x(1), x(2), x(3), out, detail)
    case (14)
      status = rm_equilibrium_quality(x(1), x(2), x(3), out, detail)
    case (15)
      status = rm_two_phase_froude_number(x(1), x(2), x(3), x(4), out, detail)
    case (16)
      status = rm_two_phase_weber_number(x(1), x(2), x(3), x(4), out, detail)
    case (17)
      status = rm_friction_gradient(x(1), x(2), x(3), x(4), out, detail)
    case (18)
      status = rm_muller_steinhagen_heck_gradient(x(1), x(2), x(3), out, detail)
    case (19)
      status = rm_superficial_gas_velocity(x(1), p64(x, 2), x(6), out, detail)
    case (20)
      status = rm_superficial_liquid_velocity(x(1), p64(x, 2), x(6), out, detail)
    case (21)
      status = rm_slip_quality(x(1), p64(x, 2), x(6), out, detail)
    case (22)
      status = rm_slip_ratio(x(1), x(2), p64(x, 3), out, detail)
    case (23)
      status = rm_friedel_multiplier(x(1), p64(x, 2), x(6), x(7), x(8), x(9), x(10), x(11), &
          out, detail)
    case (24)
      status = rm_void_weighted_density(x(1), p64(x, 2), out, detail)
    case (25)
      status = rm_momentum_density(x(1), x(2), p64(x, 3), out, detail)
    case (26)
      status = rm_hydrostatic_gradient(x(1), p64(x, 2), x(6), x(7), out, detail)
    case (27)
      status = rm_gas_velocity(x(1), x(2), p64(x, 3), x(7), out, detail)
    case (28)
      status = rm_liquid_velocity(x(1), x(2), p64(x, 3), x(7), out, detail)
    case (29)
      status = rm_drift_flux_void_fraction(x(1), p64(x, 2), x(6), x(7), x(8), out, detail)
    case (30)
      status = rm_rouhani_axelsson_void_fraction(x(1), p64(x, 2), x(6), x(7), x(8), out, detail)
    case (31)
      status = rm_chisholm_b_coefficient(x(1), x(2), out, detail)
    case (32)
      status = rm_chisholm_b_multiplier(x(1), x(2), x(3), x(4), out, detail)
    case (33)
      status = rm_chisholm_b_gradient(x(1), x(2), x(3), x(4), out, detail)
    case (34)
      status = rm_drift_flux_quality(x(1), p64(x, 2), x(6), x(7), x(8), out, detail)
    case (35)
      status = rm_total_superficial_velocity(x(1), p64(x, 2), x(6), out, detail)
    case (36)
      status = rm_fauske_void_fraction(x(1), p64(x, 2), out, detail)
    case (37)
      status = rm_huq_loth_void_fraction(x(1), p64(x, 2), out, detail)
    case (38)
      status = rm_baroczy_void_fraction(x(1), p64(x, 2), out, detail)
    case (39)
      status = rm_gronnerud_multiplier(x(1), p64(x, 2), x(6), x(7), x(8), out, detail)
    case (40)
      status = rm_gronnerud_gradient(x(1), p64(x, 2), x(6), x(7), x(8), x(9), out, detail)
    case (41)
      status = rm_gregory_scott_void_fraction(x(1), p64(x, 2), out, detail)
    case (42)
      status = rm_nicklin_wilkes_davidson_void_fraction(x(1), p64(x, 2), x(6), x(7), x(8), out, &
          detail)
    case (43)
      status = rm_dix_void_fraction(x(1), p64(x, 2), x(6), x(7), x(8), out, detail)
    case (44)
      status = rm_rouhani_axelsson_2_void_fraction(x(1), p64(x, 2), x(6), x(7), x(8), x(9), &
          out, detail)
    case (45)
      status = rm_acceleration_pressure_change(x(1), x(2), x(3), p64(x, 4), x(8), x(9), &
          p64(x, 10), out, detail)
    case (46)
      status = rm_homogeneous_acceleration_pressure_change(x(1), x(2), p64(x, 3), x(7), &
          p64(x, 8), out, detail)
    case (47)
      status = rm_thom_void_fraction(x(1), x(2), out, detail)
    case (48)
      status = rm_thom_boiling_superheat(x(1), x(2), out, detail)
    case (49)
      status = rm_cooper_pool_boiling_htc(x(1), x(2), x(3), x(4), out, detail)
    case (50)
      status = rm_chen_enhancement_factor(x(1), out, detail)
    case (51)
      status = rm_chen_suppression_factor(x(1), out, detail)
    case (52)
      status = rm_nusselt_vertical_condensation_htc(x(1), x(2), x(3), x(4), x(5), x(6), x(7), x(8), &
        out, detail)
    case (53)
      status = rm_shah_condensation_htc(x(1), x(2), x(3), out, detail)
    case (54)
      status = rm_critical_pressure_ratio_leung(x(1), out, detail)
    case (55)
      status = rm_critical_mass_flux_leung(x(1), x(2), x(3), out, detail)
    case (56)
      status = rm_critical_slip_ratio_fauske(x(1), x(2), out, detail)
    case (57)
      status = rm_critical_slip_ratio_moody(x(1), x(2), out, detail)
    case (58)
      status = rm_fitting_multiplier_homogeneous(x(1), x(2), x(3), out, detail)
    case (59)
      status = rm_fitting_multiplier_chisholm(x(1), x(2), x(3), x(4), out, detail)
    case default
      status = -1
    end select
  end function call64

  type(rm_phases_f32) function p32(x, i)
    real(c_float), intent(in) :: x(:)
    integer, intent(in) :: i
    p32 = rm_phases_f32(x(i), x(i + 1), x(i + 2), x(i + 3))
  end function p32

  ! Function number `id` of the results file at the inputs x.
  integer(c_int32_t) function call32(id, x, out, detail) result(status)
    integer, intent(in) :: id
    real(c_float), intent(in) :: x(:)
    real(c_float), intent(inout) :: out
    type(rm_error_detail), intent(out) :: detail
    select case (id)
    case (0)
      status = rm_homogeneous_void_fraction(x(1), p32(x, 2), out, detail)
    case (1)
      status = rm_homogeneous_density(x(1), p32(x, 2), out, detail)
    case (2)
      status = rm_mcadams_viscosity(x(1), p32(x, 2), out, detail)
    case (3)
      status = rm_lockhart_martinelli_xtt(x(1), p32(x, 2), out, detail)
    case (4)
      status = rm_slip_void_fraction(x(1), p32(x, 2), x(6), out, detail)
    case (5)
      status = rm_zivi_void_fraction(x(1), p32(x, 2), out, detail)
    case (6)
      status = rm_chisholm_void_fraction(x(1), p32(x, 2), out, detail)
    case (7)
      status = rm_smith_void_fraction(x(1), p32(x, 2), out, detail)
    case (8)
      status = rm_armand_void_fraction(x(1), p32(x, 2), out, detail)
    case (9)
      status = rm_lockhart_martinelli_void_fraction(x(1), p32(x, 2), out, detail)
    case (10)
      status = rm_martinelli_parameter(x(1), x(2), out, detail)
    case (11)
      status = rm_chisholm_liquid_multiplier(x(1), x(2), out, detail)
    case (12)
      status = rm_chisholm_gas_multiplier(x(1), x(2), out, detail)
    case (13)
      status = rm_lockhart_martinelli_gradient(x(1), x(2), x(3), out, detail)
    case (14)
      status = rm_equilibrium_quality(x(1), x(2), x(3), out, detail)
    case (15)
      status = rm_two_phase_froude_number(x(1), x(2), x(3), x(4), out, detail)
    case (16)
      status = rm_two_phase_weber_number(x(1), x(2), x(3), x(4), out, detail)
    case (17)
      status = rm_friction_gradient(x(1), x(2), x(3), x(4), out, detail)
    case (18)
      status = rm_muller_steinhagen_heck_gradient(x(1), x(2), x(3), out, detail)
    case (19)
      status = rm_superficial_gas_velocity(x(1), p32(x, 2), x(6), out, detail)
    case (20)
      status = rm_superficial_liquid_velocity(x(1), p32(x, 2), x(6), out, detail)
    case (21)
      status = rm_slip_quality(x(1), p32(x, 2), x(6), out, detail)
    case (22)
      status = rm_slip_ratio(x(1), x(2), p32(x, 3), out, detail)
    case (23)
      status = rm_friedel_multiplier(x(1), p32(x, 2), x(6), x(7), x(8), x(9), x(10), x(11), &
          out, detail)
    case (24)
      status = rm_void_weighted_density(x(1), p32(x, 2), out, detail)
    case (25)
      status = rm_momentum_density(x(1), x(2), p32(x, 3), out, detail)
    case (26)
      status = rm_hydrostatic_gradient(x(1), p32(x, 2), x(6), x(7), out, detail)
    case (27)
      status = rm_gas_velocity(x(1), x(2), p32(x, 3), x(7), out, detail)
    case (28)
      status = rm_liquid_velocity(x(1), x(2), p32(x, 3), x(7), out, detail)
    case (29)
      status = rm_drift_flux_void_fraction(x(1), p32(x, 2), x(6), x(7), x(8), out, detail)
    case (30)
      status = rm_rouhani_axelsson_void_fraction(x(1), p32(x, 2), x(6), x(7), x(8), out, detail)
    case (31)
      status = rm_chisholm_b_coefficient(x(1), x(2), out, detail)
    case (32)
      status = rm_chisholm_b_multiplier(x(1), x(2), x(3), x(4), out, detail)
    case (33)
      status = rm_chisholm_b_gradient(x(1), x(2), x(3), x(4), out, detail)
    case (34)
      status = rm_drift_flux_quality(x(1), p32(x, 2), x(6), x(7), x(8), out, detail)
    case (35)
      status = rm_total_superficial_velocity(x(1), p32(x, 2), x(6), out, detail)
    case (36)
      status = rm_fauske_void_fraction(x(1), p32(x, 2), out, detail)
    case (37)
      status = rm_huq_loth_void_fraction(x(1), p32(x, 2), out, detail)
    case (38)
      status = rm_baroczy_void_fraction(x(1), p32(x, 2), out, detail)
    case (39)
      status = rm_gronnerud_multiplier(x(1), p32(x, 2), x(6), x(7), x(8), out, detail)
    case (40)
      status = rm_gronnerud_gradient(x(1), p32(x, 2), x(6), x(7), x(8), x(9), out, detail)
    case (41)
      status = rm_gregory_scott_void_fraction(x(1), p32(x, 2), out, detail)
    case (42)
      status = rm_nicklin_wilkes_davidson_void_fraction(x(1), p32(x, 2), x(6), x(7), x(8), out, &
          detail)
    case (43)
      status = rm_dix_void_fraction(x(1), p32(x, 2), x(6), x(7), x(8), out, detail)
    case (44)
      status = rm_rouhani_axelsson_2_void_fraction(x(1), p32(x, 2), x(6), x(7), x(8), x(9), &
          out, detail)
    case (45)
      status = rm_acceleration_pressure_change(x(1), x(2), x(3), p32(x, 4), x(8), x(9), &
          p32(x, 10), out, detail)
    case (46)
      status = rm_homogeneous_acceleration_pressure_change(x(1), x(2), p32(x, 3), x(7), &
          p32(x, 8), out, detail)
    case (47)
      status = rm_thom_void_fraction(x(1), x(2), out, detail)
    case (48)
      status = rm_thom_boiling_superheat(x(1), x(2), out, detail)
    case (49)
      status = rm_cooper_pool_boiling_htc(x(1), x(2), x(3), x(4), out, detail)
    case (50)
      status = rm_chen_enhancement_factor(x(1), out, detail)
    case (51)
      status = rm_chen_suppression_factor(x(1), out, detail)
    case (52)
      status = rm_nusselt_vertical_condensation_htc(x(1), x(2), x(3), x(4), x(5), x(6), x(7), x(8), &
        out, detail)
    case (53)
      status = rm_shah_condensation_htc(x(1), x(2), x(3), out, detail)
    case (54)
      status = rm_critical_pressure_ratio_leung(x(1), out, detail)
    case (55)
      status = rm_critical_mass_flux_leung(x(1), x(2), x(3), out, detail)
    case (56)
      status = rm_critical_slip_ratio_fauske(x(1), x(2), out, detail)
    case (57)
      status = rm_critical_slip_ratio_moody(x(1), x(2), out, detail)
    case (58)
      status = rm_fitting_multiplier_homogeneous(x(1), x(2), x(3), out, detail)
    case (59)
      status = rm_fitting_multiplier_chisholm(x(1), x(2), x(3), x(4), out, detail)
    case default
      status = -1
    end select
  end function call32

end program replay
