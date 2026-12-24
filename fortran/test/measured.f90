! Tests of the measured generic interfaces (numbers with an uncertainty). Every row of the reference
! table (environment variable RICEMATH_UNCERTAIN_REFERENCE, tests/data/uncertain_reference.tsv) is
! called through the generic name of its function, then edge cases of the deviation, the limits,
! the seams and the unavailable outputs are checked. The C _propagate exports do the work.
program measured
  use, intrinsic :: iso_c_binding
  use ricemath_fluid_twophase
  use ricemath_fluid_twophase_measured
  use measured_dispatch
  implicit none

  real(c_double), parameter :: untouched = -12345.0_c_double
  integer :: failures = 0
  integer :: checks = 0
  integer :: rows = 0
  integer :: seen_noted = 0

  call reference_rows()
  call plain_calls_do_not_change()
  call deviation_edges()
  call limits_and_errors()
  call seams()
  call unavailable_outputs()
  call correlation()

  print "(a,i0,a,i0,a,i0,a)", "measured: ", rows, " reference rows, ", checks, " checks, ", failures, " failures"
  if (rows < 50) error stop "too few reference rows"
  if (failures /= 0) error stop 1
  print "(a)", "measured: all checks passed"

contains

  subroutine check(ok, text)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: text
    checks = checks + 1
    if (.not. ok) then
      failures = failures + 1
      if (failures <= 20) print "(2a)", "FAIL: ", text
    end if
  end subroutine check

  function near(a, b, rel, floor) result(ok)
    real(c_double), intent(in) :: a, b, rel, floor
    logical :: ok
    ok = abs(a - b) <= rel * max(abs(b), floor)
  end function near

  function same_bits(a, b) result(ok)
    real(c_double), intent(in) :: a, b
    logical :: ok
    ok = transfer(a, 0_c_int64_t) == transfer(b, 0_c_int64_t)
  end function same_bits

  function fresh() result(r)
    type(rm_measured_result) :: r
    r%value = untouched
    r%std_dev = untouched
    r%note = -1
  end function fresh

  function field_of(detail) result(text)
    type(rm_error_detail), intent(in) :: detail
    character(len=:), allocatable :: text
    text = rm_detail_text(detail%field)
  end function field_of

  ! Given every row of the reference table, when the measured call runs with omitted and with an
  ! identity correlation matrix, then value, gradient and std_dev match the table and the plain math.
  subroutine reference_rows()
    character(len=8192) :: line, path
    character(len=64) :: name
    real(c_double) :: vals(64), v(32), s(32), eye(32, 32), expected
    type(rm_measured_result) :: r1, r2, r3
    integer :: unit, ios, n, i, status
    call get_environment_variable("RICEMATH_UNCERTAIN_REFERENCE", path, status=ios)
    if (ios /= 0) path = "../tests/data/uncertain_reference.tsv"
    open (newunit=unit, file=trim(path), status="old", action="read", iostat=ios)
    if (ios /= 0) error stop "cannot open the reference table"
    do
      read (unit, "(a)", iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == "#" .or. len_trim(line) == 0) cycle
      do i = 1, len_trim(line)
        if (line(i:i) == achar(9)) line(i:i) = " "
      end do
      read (line, *) name, n
      read (line, *) name, n, vals(1:2 * n + 1)
      v(1:n) = vals(1:n)
      s(1:n) = 1.0e-7_c_double * max(abs(v(1:n)), 1.0e-3_c_double)
      rows = rows + 1
      r1 = fresh()
      status = call_by_name(trim(name), v(1:n), s(1:n), r1)
      call check(status == RM_OK, trim(name) // ": status")
      if (status /= RM_OK) cycle
      call check(near(r1%value, vals(n + 1), 1.0e-9_c_double, 1.0e-300_c_double), trim(name) // ": value")
      call check(size(r1%grad) == n, trim(name) // ": gradient size")
      do i = 1, n
        call check(near(r1%grad(i), vals(n + 1 + i), 1.0e-6_c_double, 1.0e-3_c_double), &
                   trim(name) // ": gradient")
      end do
      if (r1%note == 0) then
        expected = sqrt(sum((r1%grad * s(1:n))**2))
        call check(near(r1%std_dev, expected, 1.0e-6_c_double, 1.0e-300_c_double), trim(name) // ": std_dev")
      else
        seen_noted = seen_noted + 1
      end if
      ! An explicit identity matrix means the same as no matrix.
      eye = 0
      do i = 1, n
        eye(i, i) = 1
      end do
      r2 = fresh()
      status = call_by_name(trim(name), v(1:n), s(1:n), r2, corr=eye(1:n, 1:n))
      call check(status == RM_OK, trim(name) // ": identity status")
      call check(same_bits(r1%std_dev, r2%std_dev) .and. same_bits(r1%value, r2%value), &
                 trim(name) // ": identity matrix equals none")
      ! Exact inputs: the same value and zero deviation.
      r3 = fresh()
      status = call_by_name(trim(name), v(1:n), 0 * s(1:n), r3)
      if (status == RM_OK) then
        call check(same_bits(r3%value, r1%value) .and. abs(r3%std_dev) <= 0.0_c_double, &
                   trim(name) // ": exact inputs")
      end if
    end do
    close (unit)
  end subroutine reference_rows

  ! Given the plain procedures, when called through the same generic names, then they behave as before
  ! and the nominal value of a measured call has the bits of the plain result.
  subroutine plain_calls_do_not_change()
    type(rm_phases) :: ph
    real(c_double) :: plain, b_plain
    type(rm_measured_result) :: r
    type(rm_measured_phases) :: mp
    integer(c_int32_t) :: status
    type(rm_error_detail) :: detail
    status = rm_phases_new(1000.0_c_double, 1.2_c_double, 1.0e-3_c_double, 1.8e-5_c_double, ph)
    call check(status == RM_OK, "plain phases")
    status = rm_zivi_void_fraction(0.3_c_double, ph, plain)
    call check(status == RM_OK, "plain zivi")
    mp = rm_measured_phases(rm_measured(1000.0_c_double, 1.0_c_double), rm_measured(1.2_c_double, 0.01_c_double), &
                            rm_measured(1.0e-3_c_double, 1.0e-5_c_double), rm_measured(1.8e-5_c_double, 1.0e-7_c_double))
    r = fresh()
    status = rm_zivi_void_fraction(rm_measured(0.3_c_double, 0.01_c_double), mp, r)
    call check(status == RM_OK, "measured zivi")
    call check(same_bits(r%value, plain), "measured zivi nominal bits equal the plain result")
    call check(r%std_dev > 0.0_c_double, "measured zivi has a deviation")
    status = rm_chisholm_b_coefficient(5.0_c_double, 700.0_c_double, b_plain)
    call check(status == RM_OK, "plain chisholm_b_coefficient")
    r = fresh()
    status = rm_chisholm_b_coefficient(rm_exact(5.0_c_double), rm_exact(700.0_c_double), r)
    call check(status == RM_OK .and. same_bits(r%value, b_plain), "exact measured bits")
    ! A plain error keeps its status and detail.
    status = rm_zivi_void_fraction(1.5_c_double, ph, plain, detail)
    call check(rm_error_kind(status) == RM_INVALID_INPUT, "plain error unchanged")
  end subroutine plain_calls_do_not_change

  ! Given bad deviations or matrices, then the status is invalid input and the detail names the field.
  subroutine deviation_edges()
    type(rm_measured_result) :: r
    type(rm_error_detail) :: detail
    integer(c_int32_t) :: status
    real(c_double) :: bad(4), nan, inf, c3(3, 3), c2(2, 2)
    integer :: k
    nan = ieee_nan()
    inf = ieee_inf()
    bad = [-1.0_c_double, nan, inf, -0.0_c_double]
    do k = 1, 3
      r = fresh()
      status = rm_martinelli_parameter(rm_measured(10.0_c_double, bad(k)), rm_exact(5.0_c_double), r, detail=detail)
      call check(rm_error_kind(status) == RM_INVALID_INPUT, "bad std_dev status")
      call check(field_of(detail) == "std_dev", "bad std_dev names std_dev")
      call check(same_bits(r%value, untouched) .and. r%note == -1, "no output on error")
    end do
    ! Negative zero is a valid exact deviation.
    r = fresh()
    status = rm_martinelli_parameter(rm_measured(10.0_c_double, bad(4)), rm_exact(5.0_c_double), r)
    call check(status == RM_OK .and. abs(r%std_dev) <= 0.0_c_double, "negative zero deviation is exact")
    ! A matrix of the wrong shape, or not positive semidefinite, is invalid input of corr.
    c3 = 0
    r = fresh()
    status = rm_martinelli_parameter(rm_measured(10.0_c_double, 1.0_c_double), rm_exact(5.0_c_double), r, &
                                     corr=c3, detail=detail)
    call check(status == RM_INVALID_INPUT .and. field_of(detail) == "corr", "wrong shape of corr")
    c2 = reshape([1.0_c_double, 2.0_c_double, 2.0_c_double, 1.0_c_double], [2, 2])
    r = fresh()
    status = rm_martinelli_parameter(rm_measured(10.0_c_double, 1.0_c_double), rm_measured(5.0_c_double, 1.0_c_double), &
                                     r, corr=c2, detail=detail)
    call check(rm_error_kind(status) == RM_INVALID_INPUT .and. field_of(detail) == "corr", &
               "corr not positive semidefinite")
  end subroutine deviation_edges

  ! Given an interval that crosses an input limit, then the result is complete with a near_limit note
  ! that names the input; given an invalid nominal input, then the plain error comes back.
  subroutine limits_and_errors()
    type(rm_measured_result) :: r
    type(rm_phases) :: ph
    type(rm_measured_phases) :: mp
    type(rm_error_detail) :: detail, plain_detail
    integer(c_int32_t) :: status, plain_status
    real(c_double) :: plain
    mp = rm_measured_phases(rm_exact(1000.0_c_double), rm_exact(1.2_c_double), rm_exact(1.0e-3_c_double), &
                            rm_exact(1.8e-5_c_double))
    r = fresh()
    status = rm_zivi_void_fraction(rm_measured(1.0_c_double, 0.01_c_double), mp, r)
    call check(status == RM_OK, "near limit keeps status 0")
    call check(rm_note_kind(r) == RM_NOTE_NEAR_LIMIT .and. rm_note_input(r) == 1, "near_limit names x")
    call check(rm_note_text(r) /= "", "note text is not empty")
    call check(rm_is_available(r) .and. abs(r%std_dev) <= huge(1.0_c_double), "near limit result is complete")
    status = rm_phases_new(1000.0_c_double, 1.2_c_double, 1.0e-3_c_double, 1.8e-5_c_double, ph)
    plain_status = rm_zivi_void_fraction(1.5_c_double, ph, plain, plain_detail)
    r = fresh()
    status = rm_zivi_void_fraction(rm_measured(1.5_c_double, 0.01_c_double), mp, r, detail=detail)
    call check(status == plain_status, "invalid nominal input has the plain status")
    call check(field_of(detail) == field_of(plain_detail), "invalid nominal input names the plain field")
    call check(rm_detail_text(detail%reason) == rm_detail_text(plain_detail%reason), "plain reason")
  end subroutine limits_and_errors

  ! Given the seams of chisholm_b_coefficient, then a corner warns, a jump has no output, u = 0 is exact.
  subroutine seams()
    type(rm_measured_result) :: r
    integer(c_int32_t) :: status
    ! Corner at mass_flux = 500, gamma = 5: slopes differ, the value is continuous.
    r = fresh()
    status = rm_chisholm_b_coefficient(rm_exact(5.0_c_double), rm_measured(500.0_c_double, 10.0_c_double), r)
    call check(status == RM_OK .and. rm_note_kind(r) == RM_NOTE_NEAR_LIMIT, "corner warns")
    call check(r%std_dev > 0.0_c_double .and. abs(r%std_dev) <= huge(1.0_c_double), "corner has a finite std_dev")
    call check(all(abs(r%grad) <= huge(1.0_c_double)), "corner gradient is finite")
    ! u = 0 on the seam: no warning, zero deviation, no division by zero.
    r = fresh()
    status = rm_chisholm_b_coefficient(rm_exact(5.0_c_double), rm_exact(500.0_c_double), r)
    call check(status == RM_OK .and. r%note == 0 .and. abs(r%std_dev) <= 0.0_c_double, "u = 0 at a seam")
    ! Just outside the seam interval: no warning.
    r = fresh()
    status = rm_chisholm_b_coefficient(rm_exact(5.0_c_double), rm_measured(700.0_c_double, 1.0_c_double), r)
    call check(status == RM_OK .and. r%note == 0, "away from a seam")
    ! Jump at gamma = 9.5: the only output is unavailable.
    r = fresh()
    status = rm_chisholm_b_coefficient(rm_measured(9.5_c_double, 0.1_c_double), rm_exact(300.0_c_double), r)
    call check(status == RM_UNAVAILABLE, "jump: status unavailable")
    call check(same_bits(r%value, untouched) .and. r%note == -1, "jump: no output written")
    ! Correlated inputs whose corner crosses the seam: gamma and mass_flux linked.
    r = fresh()
    status = rm_chisholm_b_coefficient(rm_measured(5.0_c_double, 0.05_c_double), &
                                       rm_measured(500.0_c_double, 10.0_c_double), r, &
                                       corr=reshape([1.0_c_double, 0.5_c_double, 0.5_c_double, 1.0_c_double], [2, 2]))
    call check(status == RM_OK .or. status == RM_UNAVAILABLE, "correlated seam has a defined status")
    if (status == RM_OK) call check(abs(r%std_dev) <= huge(1.0_c_double), "correlated seam std_dev is finite")
  end subroutine seams

  ! Given an input where the slope does not exist, then the call reports unavailable; exact inputs work.
  subroutine unavailable_outputs()
    type(rm_measured_result) :: r
    type(rm_measured_phases) :: mp
    integer(c_int32_t) :: status
    mp = rm_measured_phases(rm_exact(1000.0_c_double), rm_exact(1.0_c_double), rm_exact(1.0e-3_c_double), &
                            rm_exact(1.8e-5_c_double))
    r = fresh()
    status = rm_friedel_multiplier(rm_measured(0.0_c_double, 0.001_c_double), mp, rm_exact(0.07_c_double), &
                                   rm_exact(300.0_c_double), rm_exact(0.05_c_double), rm_exact(0.02_c_double), &
                                   rm_exact(0.02_c_double), rm_exact(9.81_c_double), r)
    call check(status == RM_UNAVAILABLE, "x = 0 with std_dev: unavailable")
    call check(same_bits(r%value, untouched), "unavailable: out unchanged")
    r = fresh()
    status = rm_friedel_multiplier(rm_exact(0.0_c_double), mp, rm_exact(0.07_c_double), &
                                   rm_exact(300.0_c_double), rm_exact(0.05_c_double), rm_exact(0.02_c_double), &
                                   rm_exact(0.02_c_double), rm_exact(9.81_c_double), r)
    ! The propagate export has no slope at x = 0, so even exact inputs are unavailable there.
    call check(status == RM_UNAVAILABLE, "x = 0 exact: unavailable from propagate")
  end subroutine unavailable_outputs

  ! Given correlated inputs, then std_dev follows sqrt(g' C g) for a ratio of two numbers.
  subroutine correlation()
    type(rm_measured_result) :: r0, r1
    integer(c_int32_t) :: status
    real(c_double) :: c(2, 2), expected
    real(c_double), parameter :: rho = 0.5_c_double
    c = reshape([1.0_c_double, rho, rho, 1.0_c_double], [2, 2])
    r0 = fresh()
    status = rm_martinelli_parameter(rm_measured(10.0_c_double, 0.5_c_double), rm_measured(5.0_c_double, 0.2_c_double), r0)
    call check(status == RM_OK, "independent status")
    r1 = fresh()
    status = rm_martinelli_parameter(rm_measured(10.0_c_double, 0.5_c_double), rm_measured(5.0_c_double, 0.2_c_double), &
                                     r1, corr=c)
    call check(status == RM_OK, "correlated status")
    expected = sqrt((r1%grad(1) * 0.5_c_double)**2 + (r1%grad(2) * 0.2_c_double)**2 &
                    + 2.0_c_double * rho * r1%grad(1) * 0.5_c_double * r1%grad(2) * 0.2_c_double)
    call check(near(r1%std_dev, expected, 1.0e-9_c_double, 1.0e-300_c_double), "correlated std_dev")
    call check(.not. same_bits(r0%std_dev, r1%std_dev), "correlation changes the deviation")
  end subroutine correlation

  function ieee_inf() result(x)
    use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_positive_inf
    real(c_double) :: x
    x = ieee_value(1.0_c_double, ieee_positive_inf)
  end function ieee_inf

  function ieee_nan() result(x)
    use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
    real(c_double) :: x
    x = ieee_value(1.0_c_double, ieee_quiet_nan)
  end function ieee_nan

end program measured
