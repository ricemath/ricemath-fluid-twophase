! Fortran binding of the ricemath-fluid-twophase C library (capi/include/ricemath_fluidtwophase.h).
! Each function returns a status: 0 is success and `out` holds the result. Any other status leaves
! `out` unchanged; rm_error_kind gives the kind. The optional `detail` names the wrong input.
! Each name accepts real(c_double) or real(c_float) arguments, all of the same kind.
module ricemath_fluid_twophase
  use, intrinsic :: iso_c_binding
  implicit none
  private

  integer(c_int32_t), parameter, public :: RM_OK = 0
  integer(c_int32_t), parameter, public :: RM_INVALID_INPUT = 1
  integer(c_int32_t), parameter, public :: RM_NO_VALUE = 2
  integer(c_int32_t), parameter, public :: RM_NULL_POINTER = 3
  integer(c_int32_t), parameter, public :: RM_PANIC = 4
  integer(c_int32_t), parameter, public :: RM_UNKNOWN_ERROR = 5

  ! Constants C of the Chisholm method. The first letter is the liquid, the second is the gas:
  ! T for turbulent flow, V for viscous (laminar) flow.
  real(c_double), parameter, public :: RM_CHISHOLM_C_TT = 20.0_c_double
  real(c_double), parameter, public :: RM_CHISHOLM_C_VT = 12.0_c_double
  real(c_double), parameter, public :: RM_CHISHOLM_C_TV = 10.0_c_double
  real(c_double), parameter, public :: RM_CHISHOLM_C_VV = 5.0_c_double
  real(c_double), parameter, public :: RM_SMITH_K = 0.4_c_double

  ! Bits of rm_error_detail%set: the fields of the detail that hold a value.
  integer(c_int32_t), parameter, public :: RM_DETAIL_EXPECTED = 1
  integer(c_int32_t), parameter, public :: RM_DETAIL_FOUND = 2
  integer(c_int32_t), parameter, public :: RM_DETAIL_INDEX = 4
  integer(c_int32_t), parameter, public :: RM_DETAIL_EXPECTED_VALUE = 8
  integer(c_int32_t), parameter, public :: RM_DETAIL_FOUND_VALUE = 16

  ! Density and dynamic viscosity of the liquid and of the gas. Make it with rm_phases_new.
  type, bind(c), public :: rm_phases
    real(c_double) :: rho_liquid = 0
    real(c_double) :: rho_gas = 0
    real(c_double) :: mu_liquid = 0
    real(c_double) :: mu_gas = 0
  end type rm_phases

  ! Density and dynamic viscosity of the liquid and of the gas. Make it with rm_phases_new.
  type, bind(c), public :: rm_phases_f32
    real(c_float) :: rho_liquid = 0
    real(c_float) :: rho_gas = 0
    real(c_float) :: mu_liquid = 0
    real(c_float) :: mu_gas = 0
  end type rm_phases_f32

  ! Facts about an error. Use rm_detail_text to read `field` and `reason`.
  type, bind(c), public :: rm_error_detail
    integer(c_int32_t) :: code = 0
    integer(c_int32_t) :: set = 0
    integer(c_int64_t) :: expected = 0
    integer(c_int64_t) :: found = 0
    integer(c_int64_t) :: index = 0
    real(c_double) :: expected_value = 0
    real(c_double) :: found_value = 0
    character(kind=c_char) :: field(32) = c_null_char
    character(kind=c_char) :: reason(128) = c_null_char
  end type rm_error_detail

  public :: rm_error_kind, rm_error_kind_name, rm_version, rm_detail_text

  public :: rm_phases_new
  public :: rm_homogeneous_void_fraction
  public :: rm_homogeneous_density
  public :: rm_mcadams_viscosity
  public :: rm_lockhart_martinelli_xtt
  public :: rm_slip_void_fraction
  public :: rm_zivi_void_fraction
  public :: rm_chisholm_void_fraction
  public :: rm_smith_void_fraction
  public :: rm_armand_void_fraction
  public :: rm_lockhart_martinelli_void_fraction
  public :: rm_martinelli_parameter
  public :: rm_chisholm_liquid_multiplier
  public :: rm_chisholm_gas_multiplier
  public :: rm_lockhart_martinelli_gradient
  public :: rm_equilibrium_quality
  public :: rm_two_phase_froude_number
  public :: rm_two_phase_weber_number
  public :: rm_friction_gradient
  public :: rm_muller_steinhagen_heck_gradient
  public :: rm_superficial_gas_velocity
  public :: rm_superficial_liquid_velocity
  public :: rm_slip_quality
  public :: rm_slip_ratio
  public :: rm_friedel_multiplier
  public :: rm_void_weighted_density
  public :: rm_momentum_density
  public :: rm_hydrostatic_gradient
  public :: rm_gas_velocity
  public :: rm_liquid_velocity
  public :: rm_drift_flux_void_fraction
  public :: rm_rouhani_axelsson_void_fraction
  public :: rm_chisholm_b_coefficient
  public :: rm_chisholm_b_multiplier
  public :: rm_chisholm_b_gradient
  public :: rm_drift_flux_quality
  public :: rm_total_superficial_velocity
  public :: rm_gronnerud_multiplier
  public :: rm_gronnerud_gradient
  public :: rm_acceleration_pressure_change
  public :: rm_homogeneous_acceleration_pressure_change
  public :: rm_gregory_scott_void_fraction
  public :: rm_nicklin_wilkes_davidson_void_fraction
  public :: rm_dix_void_fraction
  public :: rm_rouhani_axelsson_2_void_fraction
  public :: rm_fauske_void_fraction
  public :: rm_huq_loth_void_fraction
  public :: rm_baroczy_void_fraction

  public :: rm_thom_void_fraction
  public :: rm_thom_boiling_superheat
  public :: rm_cooper_pool_boiling_htc
  public :: rm_chen_enhancement_factor
  public :: rm_chen_suppression_factor
  public :: rm_nusselt_vertical_condensation_htc
  public :: rm_shah_condensation_htc
  public :: rm_critical_pressure_ratio_leung
  public :: rm_critical_mass_flux_leung
  public :: rm_critical_slip_ratio_fauske
  public :: rm_critical_slip_ratio_moody
  public :: rm_fitting_multiplier_homogeneous
  public :: rm_fitting_multiplier_chisholm

  interface
    ! The kind of a status, 0 to 5.
    function rm_error_kind(status) result(kind) bind(c, name="rm_fluidtwophase_error_kind")
      import :: c_int32_t
      integer(c_int32_t), value :: status
      integer(c_int32_t) :: kind
    end function rm_error_kind
    function c_error_kind_name(status) result(text) &
        bind(c, name="rm_fluidtwophase_error_kind_name")
      import :: c_int32_t, c_ptr
      integer(c_int32_t), value :: status
      type(c_ptr) :: text
    end function c_error_kind_name
    function c_version() result(text) bind(c, name="rm_fluidtwophase_version")
      import :: c_ptr
      type(c_ptr) :: text
    end function c_version
    function c_strlen(text) result(n) bind(c, name="strlen")
      import :: c_ptr, c_size_t
      type(c_ptr), value :: text
      integer(c_size_t) :: n
    end function c_strlen
  end interface

  ! Check the density and the viscosity of both phases and pack them.
  interface rm_phases_new
    function c_phases_new(rho_liquid, rho_gas, mu_liquid, mu_gas, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_phases_new")
      import :: c_int32_t, c_double, rm_error_detail, rm_phases
      real(c_double), value :: rho_liquid, rho_gas, mu_liquid, mu_gas
      type(rm_phases), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_phases_new
    function c_phases_new_f32(rho_liquid, rho_gas, mu_liquid, mu_gas, out, detail &
        ) result(status) &
        bind(c, name="rm_fluidtwophase_phases_new_f32")
      import :: c_int32_t, c_float, rm_error_detail, rm_phases_f32
      real(c_float), value :: rho_liquid, rho_gas, mu_liquid, mu_gas
      type(rm_phases_f32), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_phases_new_f32
  end interface rm_phases_new

  ! Tells you how much of the pipe cross-section the gas fills, when gas and liquid move at the
  ! same speed.
  interface rm_homogeneous_void_fraction
    function c_homogeneous_void_fraction(x, phases, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_homogeneous_void_fraction")
      import :: c_int32_t, c_double, rm_error_detail, rm_phases
      real(c_double), value :: x
      type(rm_phases), intent(in) :: phases
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_homogeneous_void_fraction
    function c_homogeneous_void_fraction_f32(x, phases, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_homogeneous_void_fraction_f32")
      import :: c_int32_t, c_float, rm_error_detail, rm_phases_f32
      real(c_float), value :: x
      type(rm_phases_f32), intent(in) :: phases
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_homogeneous_void_fraction_f32
  end interface rm_homogeneous_void_fraction

  ! Tells you the density of the gas-liquid mixture, when gas and liquid move at the same speed.
  interface rm_homogeneous_density
    function c_homogeneous_density(x, phases, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_homogeneous_density")
      import :: c_int32_t, c_double, rm_error_detail, rm_phases
      real(c_double), value :: x
      type(rm_phases), intent(in) :: phases
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_homogeneous_density
    function c_homogeneous_density_f32(x, phases, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_homogeneous_density_f32")
      import :: c_int32_t, c_float, rm_error_detail, rm_phases_f32
      real(c_float), value :: x
      type(rm_phases_f32), intent(in) :: phases
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_homogeneous_density_f32
  end interface rm_homogeneous_density

  ! Tells you the viscosity of the gas-liquid mixture, when you treat it as one fluid.
  interface rm_mcadams_viscosity
    function c_mcadams_viscosity(x, phases, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_mcadams_viscosity")
      import :: c_int32_t, c_double, rm_error_detail, rm_phases
      real(c_double), value :: x
      type(rm_phases), intent(in) :: phases
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_mcadams_viscosity
    function c_mcadams_viscosity_f32(x, phases, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_mcadams_viscosity_f32")
      import :: c_int32_t, c_float, rm_error_detail, rm_phases_f32
      real(c_float), value :: x
      type(rm_phases_f32), intent(in) :: phases
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_mcadams_viscosity_f32
  end interface rm_mcadams_viscosity

  ! Tells you how much the liquid dominates the flow, as one number.
  interface rm_lockhart_martinelli_xtt
    function c_lockhart_martinelli_xtt(x, phases, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_lockhart_martinelli_xtt")
      import :: c_int32_t, c_double, rm_error_detail, rm_phases
      real(c_double), value :: x
      type(rm_phases), intent(in) :: phases
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_lockhart_martinelli_xtt
    function c_lockhart_martinelli_xtt_f32(x, phases, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_lockhart_martinelli_xtt_f32")
      import :: c_int32_t, c_float, rm_error_detail, rm_phases_f32
      real(c_float), value :: x
      type(rm_phases_f32), intent(in) :: phases
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_lockhart_martinelli_xtt_f32
  end interface rm_lockhart_martinelli_xtt

  ! Tells you how much of the pipe cross-section the gas fills, when you know the quality and
  ! how much faster the gas moves than the liquid.
  interface rm_slip_void_fraction
    function c_slip_void_fraction(x, phases, slip, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_slip_void_fraction")
      import :: c_int32_t, c_double, rm_error_detail, rm_phases
      real(c_double), value :: x, slip
      type(rm_phases), intent(in) :: phases
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_slip_void_fraction
    function c_slip_void_fraction_f32(x, phases, slip, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_slip_void_fraction_f32")
      import :: c_int32_t, c_float, rm_error_detail, rm_phases_f32
      real(c_float), value :: x, slip
      type(rm_phases_f32), intent(in) :: phases
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_slip_void_fraction_f32
  end interface rm_slip_void_fraction

  ! Tells you the void fraction with a simple guess for how much faster the gas moves.
  interface rm_zivi_void_fraction
    function c_zivi_void_fraction(x, phases, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_zivi_void_fraction")
      import :: c_int32_t, c_double, rm_error_detail, rm_phases
      real(c_double), value :: x
      type(rm_phases), intent(in) :: phases
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_zivi_void_fraction
    function c_zivi_void_fraction_f32(x, phases, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_zivi_void_fraction_f32")
      import :: c_int32_t, c_float, rm_error_detail, rm_phases_f32
      real(c_float), value :: x
      type(rm_phases_f32), intent(in) :: phases
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_zivi_void_fraction_f32
  end interface rm_zivi_void_fraction

  ! Tells you the void fraction with a guess for the speed difference that also depends on the
  ! quality.
  interface rm_chisholm_void_fraction
    function c_chisholm_void_fraction(x, phases, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_chisholm_void_fraction")
      import :: c_int32_t, c_double, rm_error_detail, rm_phases
      real(c_double), value :: x
      type(rm_phases), intent(in) :: phases
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_chisholm_void_fraction
    function c_chisholm_void_fraction_f32(x, phases, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_chisholm_void_fraction_f32")
      import :: c_int32_t, c_float, rm_error_detail, rm_phases_f32
      real(c_float), value :: x
      type(rm_phases_f32), intent(in) :: phases
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_chisholm_void_fraction_f32
  end interface rm_chisholm_void_fraction

  ! Tells you the void fraction with a model in which part of the liquid moves with the gas.
  interface rm_smith_void_fraction
    function c_smith_void_fraction(x, phases, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_smith_void_fraction")
      import :: c_int32_t, c_double, rm_error_detail, rm_phases
      real(c_double), value :: x
      type(rm_phases), intent(in) :: phases
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_smith_void_fraction
    function c_smith_void_fraction_f32(x, phases, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_smith_void_fraction_f32")
      import :: c_int32_t, c_float, rm_error_detail, rm_phases_f32
      real(c_float), value :: x
      type(rm_phases_f32), intent(in) :: phases
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_smith_void_fraction_f32
  end interface rm_smith_void_fraction

  ! Tells you the void fraction as a fixed share of the well mixed value.
  interface rm_armand_void_fraction
    function c_armand_void_fraction(x, phases, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_armand_void_fraction")
      import :: c_int32_t, c_double, rm_error_detail, rm_phases
      real(c_double), value :: x
      type(rm_phases), intent(in) :: phases
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_armand_void_fraction
    function c_armand_void_fraction_f32(x, phases, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_armand_void_fraction_f32")
      import :: c_int32_t, c_float, rm_error_detail, rm_phases_f32
      real(c_float), value :: x
      type(rm_phases_f32), intent(in) :: phases
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_armand_void_fraction_f32
  end interface rm_armand_void_fraction

  ! Tells you the void fraction from the Lockhart-Martinelli parameter, which compares the
  ! liquid and the gas.
  interface rm_lockhart_martinelli_void_fraction
    function c_lockhart_martinelli_void_fraction(x, phases, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_lockhart_martinelli_void_fraction")
      import :: c_int32_t, c_double, rm_error_detail, rm_phases
      real(c_double), value :: x
      type(rm_phases), intent(in) :: phases
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_lockhart_martinelli_void_fraction
    function c_lockhart_martinelli_void_fraction_f32(x, phases, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_lockhart_martinelli_void_fraction_f32")
      import :: c_int32_t, c_float, rm_error_detail, rm_phases_f32
      real(c_float), value :: x
      type(rm_phases_f32), intent(in) :: phases
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_lockhart_martinelli_void_fraction_f32
  end interface rm_lockhart_martinelli_void_fraction

  ! Tells you how much the liquid dominates the pressure loss.
  interface rm_martinelli_parameter
    function c_martinelli_parameter(dp_liquid, dp_gas, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_martinelli_parameter")
      import :: c_int32_t, c_double, rm_error_detail
      real(c_double), value :: dp_liquid, dp_gas
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_martinelli_parameter
    function c_martinelli_parameter_f32(dp_liquid, dp_gas, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_martinelli_parameter_f32")
      import :: c_int32_t, c_float, rm_error_detail
      real(c_float), value :: dp_liquid, dp_gas
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_martinelli_parameter_f32
  end interface rm_martinelli_parameter

  ! Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid
  ! alone.
  interface rm_chisholm_liquid_multiplier
    function c_chisholm_liquid_multiplier(martinelli, c, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_chisholm_liquid_multiplier")
      import :: c_int32_t, c_double, rm_error_detail
      real(c_double), value :: martinelli, c
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_chisholm_liquid_multiplier
    function c_chisholm_liquid_multiplier_f32(martinelli, c, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_chisholm_liquid_multiplier_f32")
      import :: c_int32_t, c_float, rm_error_detail
      real(c_float), value :: martinelli, c
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_chisholm_liquid_multiplier_f32
  end interface rm_chisholm_liquid_multiplier

  ! Tells you how many times the two-phase pressure loss is bigger than the loss of the gas
  ! alone.
  interface rm_chisholm_gas_multiplier
    function c_chisholm_gas_multiplier(martinelli, c, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_chisholm_gas_multiplier")
      import :: c_int32_t, c_double, rm_error_detail
      real(c_double), value :: martinelli, c
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_chisholm_gas_multiplier
    function c_chisholm_gas_multiplier_f32(martinelli, c, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_chisholm_gas_multiplier_f32")
      import :: c_int32_t, c_float, rm_error_detail
      real(c_float), value :: martinelli, c
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_chisholm_gas_multiplier_f32
  end interface rm_chisholm_gas_multiplier

  ! Tells you the pressure loss for each metre of pipe for the gas-liquid flow, when you know
  ! the loss of each phase alone.
  interface rm_lockhart_martinelli_gradient
    function c_lockhart_martinelli_gradient(dp_liquid, dp_gas, c, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_lockhart_martinelli_gradient")
      import :: c_int32_t, c_double, rm_error_detail
      real(c_double), value :: dp_liquid, dp_gas, c
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_lockhart_martinelli_gradient
    function c_lockhart_martinelli_gradient_f32(dp_liquid, dp_gas, c, out, detail &
        ) result(status) &
        bind(c, name="rm_fluidtwophase_lockhart_martinelli_gradient_f32")
      import :: c_int32_t, c_float, rm_error_detail
      real(c_float), value :: dp_liquid, dp_gas, c
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_lockhart_martinelli_gradient_f32
  end interface rm_lockhart_martinelli_gradient

  ! Tells you the quality from the heat content of the fluid.
  interface rm_equilibrium_quality
    function c_equilibrium_quality(enthalpy, h_liquid, h_gas, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_equilibrium_quality")
      import :: c_int32_t, c_double, rm_error_detail
      real(c_double), value :: enthalpy, h_liquid, h_gas
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_equilibrium_quality
    function c_equilibrium_quality_f32(enthalpy, h_liquid, h_gas, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_equilibrium_quality_f32")
      import :: c_int32_t, c_float, rm_error_detail
      real(c_float), value :: enthalpy, h_liquid, h_gas
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_equilibrium_quality_f32
  end interface rm_equilibrium_quality

  ! Tells you how strong the push of the flow is compared to gravity, for the mixture.
  interface rm_two_phase_froude_number
    function c_two_phase_froude_number(mass_flux, density, diameter, g, out, detail &
        ) result(status) &
        bind(c, name="rm_fluidtwophase_two_phase_froude_number")
      import :: c_int32_t, c_double, rm_error_detail
      real(c_double), value :: mass_flux, density, diameter, g
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_two_phase_froude_number
    function c_two_phase_froude_number_f32(mass_flux, density, diameter, g, out, detail &
        ) result(status) &
        bind(c, name="rm_fluidtwophase_two_phase_froude_number_f32")
      import :: c_int32_t, c_float, rm_error_detail
      real(c_float), value :: mass_flux, density, diameter, g
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_two_phase_froude_number_f32
  end interface rm_two_phase_froude_number

  ! Tells you how strong the push of the flow is compared to surface tension, for the mixture.
  interface rm_two_phase_weber_number
    function c_two_phase_weber_number(mass_flux, density, diameter, sigma, out, detail &
        ) result(status) &
        bind(c, name="rm_fluidtwophase_two_phase_weber_number")
      import :: c_int32_t, c_double, rm_error_detail
      real(c_double), value :: mass_flux, density, diameter, sigma
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_two_phase_weber_number
    function c_two_phase_weber_number_f32(mass_flux, density, diameter, sigma, out, detail &
        ) result(status) &
        bind(c, name="rm_fluidtwophase_two_phase_weber_number_f32")
      import :: c_int32_t, c_float, rm_error_detail
      real(c_float), value :: mass_flux, density, diameter, sigma
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_two_phase_weber_number_f32
  end interface rm_two_phase_weber_number

  ! Tells you the pressure loss for each metre of pipe for one fluid.
  interface rm_friction_gradient
    function c_friction_gradient(darcy_f, mass_flux, diameter, density, out, detail &
        ) result(status) &
        bind(c, name="rm_fluidtwophase_friction_gradient")
      import :: c_int32_t, c_double, rm_error_detail
      real(c_double), value :: darcy_f, mass_flux, diameter, density
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_friction_gradient
    function c_friction_gradient_f32(darcy_f, mass_flux, diameter, density, out, detail &
        ) result(status) &
        bind(c, name="rm_fluidtwophase_friction_gradient_f32")
      import :: c_int32_t, c_float, rm_error_detail
      real(c_float), value :: darcy_f, mass_flux, diameter, density
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_friction_gradient_f32
  end interface rm_friction_gradient

  ! Tells you the pressure loss for each metre of pipe for the gas-liquid flow, from the loss of
  ! each phase alone and the quality.
  interface rm_muller_steinhagen_heck_gradient
    function c_muller_steinhagen_heck_gradient(x, dp_liquid_only, dp_gas_only, out, detail &
        ) result(status) &
        bind(c, name="rm_fluidtwophase_muller_steinhagen_heck_gradient")
      import :: c_int32_t, c_double, rm_error_detail
      real(c_double), value :: x, dp_liquid_only, dp_gas_only
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_muller_steinhagen_heck_gradient
    function c_muller_steinhagen_heck_gradient_f32(x, dp_liquid_only, dp_gas_only, out, detail &
        ) result(status) &
        bind(c, name="rm_fluidtwophase_muller_steinhagen_heck_gradient_f32")
      import :: c_int32_t, c_float, rm_error_detail
      real(c_float), value :: x, dp_liquid_only, dp_gas_only
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_muller_steinhagen_heck_gradient_f32
  end interface rm_muller_steinhagen_heck_gradient

  ! Tells you how fast the gas would move if it filled the whole pipe cross-section alone.
  interface rm_superficial_gas_velocity
    function c_superficial_gas_velocity(x, phases, mass_flux, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_superficial_gas_velocity")
      import :: c_int32_t, c_double, rm_error_detail, rm_phases
      real(c_double), value :: x, mass_flux
      type(rm_phases), intent(in) :: phases
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_superficial_gas_velocity
    function c_superficial_gas_velocity_f32(x, phases, mass_flux, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_superficial_gas_velocity_f32")
      import :: c_int32_t, c_float, rm_error_detail, rm_phases_f32
      real(c_float), value :: x, mass_flux
      type(rm_phases_f32), intent(in) :: phases
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_superficial_gas_velocity_f32
  end interface rm_superficial_gas_velocity

  ! Tells you how fast the liquid would move if it filled the whole pipe cross-section alone.
  interface rm_superficial_liquid_velocity
    function c_superficial_liquid_velocity(x, phases, mass_flux, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_superficial_liquid_velocity")
      import :: c_int32_t, c_double, rm_error_detail, rm_phases
      real(c_double), value :: x, mass_flux
      type(rm_phases), intent(in) :: phases
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_superficial_liquid_velocity
    function c_superficial_liquid_velocity_f32(x, phases, mass_flux, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_superficial_liquid_velocity_f32")
      import :: c_int32_t, c_float, rm_error_detail, rm_phases_f32
      real(c_float), value :: x, mass_flux
      type(rm_phases_f32), intent(in) :: phases
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_superficial_liquid_velocity_f32
  end interface rm_superficial_liquid_velocity

  ! Tells you the quality from the void fraction and the slip ratio.
  interface rm_slip_quality
    function c_slip_quality(alpha, phases, slip, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_slip_quality")
      import :: c_int32_t, c_double, rm_error_detail, rm_phases
      real(c_double), value :: alpha, slip
      type(rm_phases), intent(in) :: phases
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_slip_quality
    function c_slip_quality_f32(alpha, phases, slip, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_slip_quality_f32")
      import :: c_int32_t, c_float, rm_error_detail, rm_phases_f32
      real(c_float), value :: alpha, slip
      type(rm_phases_f32), intent(in) :: phases
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_slip_quality_f32
  end interface rm_slip_quality

  ! Tells you how much faster the gas moves than the liquid, when you know the quality and the
  ! void fraction.
  interface rm_slip_ratio
    function c_slip_ratio(x, alpha, phases, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_slip_ratio")
      import :: c_int32_t, c_double, rm_error_detail, rm_phases
      real(c_double), value :: x, alpha
      type(rm_phases), intent(in) :: phases
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_slip_ratio
    function c_slip_ratio_f32(x, alpha, phases, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_slip_ratio_f32")
      import :: c_int32_t, c_float, rm_error_detail, rm_phases_f32
      real(c_float), value :: x, alpha
      type(rm_phases_f32), intent(in) :: phases
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_slip_ratio_f32
  end interface rm_slip_ratio

  ! Tells you how many times the two-phase pressure loss is bigger than the loss of the whole
  ! flow as liquid.
  interface rm_friedel_multiplier
    function c_friedel_multiplier(x, phases, sigma, mass_flux, diameter, f_liquid_only, &
        f_gas_only, g, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_friedel_multiplier")
      import :: c_int32_t, c_double, rm_error_detail, rm_phases
      real(c_double), value :: x, sigma, mass_flux, diameter, f_liquid_only, f_gas_only, g
      type(rm_phases), intent(in) :: phases
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_friedel_multiplier
    function c_friedel_multiplier_f32(x, phases, sigma, mass_flux, diameter, f_liquid_only, &
        f_gas_only, g, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_friedel_multiplier_f32")
      import :: c_int32_t, c_float, rm_error_detail, rm_phases_f32
      real(c_float), value :: x, sigma, mass_flux, diameter, f_liquid_only, f_gas_only, g
      type(rm_phases_f32), intent(in) :: phases
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_friedel_multiplier_f32
  end interface rm_friedel_multiplier

  ! Tells you the average density of the gas-liquid mixture in a piece of pipe.
  interface rm_void_weighted_density
    function c_void_weighted_density(alpha, phases, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_void_weighted_density")
      import :: c_int32_t, c_double, rm_error_detail, rm_phases
      real(c_double), value :: alpha
      type(rm_phases), intent(in) :: phases
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_void_weighted_density
    function c_void_weighted_density_f32(alpha, phases, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_void_weighted_density_f32")
      import :: c_int32_t, c_float, rm_error_detail, rm_phases_f32
      real(c_float), value :: alpha
      type(rm_phases_f32), intent(in) :: phases
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_void_weighted_density_f32
  end interface rm_void_weighted_density

  ! Tells you the density that gives the right momentum (the push) of the flow.
  interface rm_momentum_density
    function c_momentum_density(x, alpha, phases, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_momentum_density")
      import :: c_int32_t, c_double, rm_error_detail, rm_phases
      real(c_double), value :: x, alpha
      type(rm_phases), intent(in) :: phases
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_momentum_density
    function c_momentum_density_f32(x, alpha, phases, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_momentum_density_f32")
      import :: c_int32_t, c_float, rm_error_detail, rm_phases_f32
      real(c_float), value :: x, alpha
      type(rm_phases_f32), intent(in) :: phases
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_momentum_density_f32
  end interface rm_momentum_density

  ! Tells you the pressure change for each metre of pipe that comes from the weight of the
  ! fluid.
  interface rm_hydrostatic_gradient
    function c_hydrostatic_gradient(alpha, phases, g, sin_angle, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_hydrostatic_gradient")
      import :: c_int32_t, c_double, rm_error_detail, rm_phases
      real(c_double), value :: alpha, g, sin_angle
      type(rm_phases), intent(in) :: phases
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_hydrostatic_gradient
    function c_hydrostatic_gradient_f32(alpha, phases, g, sin_angle, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_hydrostatic_gradient_f32")
      import :: c_int32_t, c_float, rm_error_detail, rm_phases_f32
      real(c_float), value :: alpha, g, sin_angle
      type(rm_phases_f32), intent(in) :: phases
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_hydrostatic_gradient_f32
  end interface rm_hydrostatic_gradient

  ! Tells you how fast the gas really moves in the pipe.
  interface rm_gas_velocity
    function c_gas_velocity(x, alpha, phases, mass_flux, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_gas_velocity")
      import :: c_int32_t, c_double, rm_error_detail, rm_phases
      real(c_double), value :: x, alpha, mass_flux
      type(rm_phases), intent(in) :: phases
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_gas_velocity
    function c_gas_velocity_f32(x, alpha, phases, mass_flux, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_gas_velocity_f32")
      import :: c_int32_t, c_float, rm_error_detail, rm_phases_f32
      real(c_float), value :: x, alpha, mass_flux
      type(rm_phases_f32), intent(in) :: phases
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_gas_velocity_f32
  end interface rm_gas_velocity

  ! Tells you how fast the liquid really moves in the pipe.
  interface rm_liquid_velocity
    function c_liquid_velocity(x, alpha, phases, mass_flux, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_liquid_velocity")
      import :: c_int32_t, c_double, rm_error_detail, rm_phases
      real(c_double), value :: x, alpha, mass_flux
      type(rm_phases), intent(in) :: phases
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_liquid_velocity
    function c_liquid_velocity_f32(x, alpha, phases, mass_flux, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_liquid_velocity_f32")
      import :: c_int32_t, c_float, rm_error_detail, rm_phases_f32
      real(c_float), value :: x, alpha, mass_flux
      type(rm_phases_f32), intent(in) :: phases
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_liquid_velocity_f32
  end interface rm_liquid_velocity

  ! Tells you how much of the pipe the gas fills, when you know how the gas spreads over the
  ! cross-section and how fast it rises through the liquid.
  interface rm_drift_flux_void_fraction
    function c_drift_flux_void_fraction(x, phases, mass_flux, c0, drift_velocity, out, detail &
        ) result(status) &
        bind(c, name="rm_fluidtwophase_drift_flux_void_fraction")
      import :: c_int32_t, c_double, rm_error_detail, rm_phases
      real(c_double), value :: x, mass_flux, c0, drift_velocity
      type(rm_phases), intent(in) :: phases
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_drift_flux_void_fraction
    function c_drift_flux_void_fraction_f32(x, phases, mass_flux, c0, drift_velocity, out, &
        detail) result(status) &
        bind(c, name="rm_fluidtwophase_drift_flux_void_fraction_f32")
      import :: c_int32_t, c_float, rm_error_detail, rm_phases_f32
      real(c_float), value :: x, mass_flux, c0, drift_velocity
      type(rm_phases_f32), intent(in) :: phases
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_drift_flux_void_fraction_f32
  end interface rm_drift_flux_void_fraction

  ! Tells you the void fraction with a drift-flux estimate that needs no fitted constant from
  ! you.
  interface rm_rouhani_axelsson_void_fraction
    function c_rouhani_axelsson_void_fraction(x, phases, sigma, mass_flux, g, out, detail &
        ) result(status) &
        bind(c, name="rm_fluidtwophase_rouhani_axelsson_void_fraction")
      import :: c_int32_t, c_double, rm_error_detail, rm_phases
      real(c_double), value :: x, sigma, mass_flux, g
      type(rm_phases), intent(in) :: phases
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_rouhani_axelsson_void_fraction
    function c_rouhani_axelsson_void_fraction_f32(x, phases, sigma, mass_flux, g, out, detail &
        ) result(status) &
        bind(c, name="rm_fluidtwophase_rouhani_axelsson_void_fraction_f32")
      import :: c_int32_t, c_float, rm_error_detail, rm_phases_f32
      real(c_float), value :: x, sigma, mass_flux, g
      type(rm_phases_f32), intent(in) :: phases
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_rouhani_axelsson_void_fraction_f32
  end interface rm_rouhani_axelsson_void_fraction

  ! Tells you the B coefficient that the Chisholm B method needs.
  interface rm_chisholm_b_coefficient
    function c_chisholm_b_coefficient(gamma, mass_flux, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_chisholm_b_coefficient")
      import :: c_int32_t, c_double, rm_error_detail
      real(c_double), value :: gamma, mass_flux
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_chisholm_b_coefficient
    function c_chisholm_b_coefficient_f32(gamma, mass_flux, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_chisholm_b_coefficient_f32")
      import :: c_int32_t, c_float, rm_error_detail
      real(c_float), value :: gamma, mass_flux
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_chisholm_b_coefficient_f32
  end interface rm_chisholm_b_coefficient

  ! Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid
  ! alone, with the Chisholm B method.
  interface rm_chisholm_b_multiplier
    function c_chisholm_b_multiplier(x, dp_liquid_only, dp_gas_only, mass_flux, out, detail &
        ) result(status) &
        bind(c, name="rm_fluidtwophase_chisholm_b_multiplier")
      import :: c_int32_t, c_double, rm_error_detail
      real(c_double), value :: x, dp_liquid_only, dp_gas_only, mass_flux
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_chisholm_b_multiplier
    function c_chisholm_b_multiplier_f32(x, dp_liquid_only, dp_gas_only, mass_flux, out, detail &
        ) result(status) &
        bind(c, name="rm_fluidtwophase_chisholm_b_multiplier_f32")
      import :: c_int32_t, c_float, rm_error_detail
      real(c_float), value :: x, dp_liquid_only, dp_gas_only, mass_flux
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_chisholm_b_multiplier_f32
  end interface rm_chisholm_b_multiplier

  ! Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the
  ! Chisholm B method.
  interface rm_chisholm_b_gradient
    function c_chisholm_b_gradient(x, dp_liquid_only, dp_gas_only, mass_flux, out, detail &
        ) result(status) &
        bind(c, name="rm_fluidtwophase_chisholm_b_gradient")
      import :: c_int32_t, c_double, rm_error_detail
      real(c_double), value :: x, dp_liquid_only, dp_gas_only, mass_flux
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_chisholm_b_gradient
    function c_chisholm_b_gradient_f32(x, dp_liquid_only, dp_gas_only, mass_flux, out, detail &
        ) result(status) &
        bind(c, name="rm_fluidtwophase_chisholm_b_gradient_f32")
      import :: c_int32_t, c_float, rm_error_detail
      real(c_float), value :: x, dp_liquid_only, dp_gas_only, mass_flux
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_chisholm_b_gradient_f32
  end interface rm_chisholm_b_gradient

  ! Tells you the quality that gives a void fraction that you know, in the drift-flux model.
  interface rm_drift_flux_quality
    function c_drift_flux_quality(alpha, phases, mass_flux, c0, drift_velocity, out, detail &
        ) result(status) &
        bind(c, name="rm_fluidtwophase_drift_flux_quality")
      import :: c_int32_t, c_double, rm_error_detail, rm_phases
      real(c_double), value :: alpha, mass_flux, c0, drift_velocity
      type(rm_phases), intent(in) :: phases
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_drift_flux_quality
    function c_drift_flux_quality_f32(alpha, phases, mass_flux, c0, drift_velocity, out, detail &
        ) result(status) &
        bind(c, name="rm_fluidtwophase_drift_flux_quality_f32")
      import :: c_int32_t, c_float, rm_error_detail, rm_phases_f32
      real(c_float), value :: alpha, mass_flux, c0, drift_velocity
      type(rm_phases_f32), intent(in) :: phases
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_drift_flux_quality_f32
  end interface rm_drift_flux_quality

  ! Tells you the speed that the whole flow would have in the pipe.
  interface rm_total_superficial_velocity
    function c_total_superficial_velocity(x, phases, mass_flux, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_total_superficial_velocity")
      import :: c_int32_t, c_double, rm_error_detail, rm_phases
      real(c_double), value :: x, mass_flux
      type(rm_phases), intent(in) :: phases
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_total_superficial_velocity
    function c_total_superficial_velocity_f32(x, phases, mass_flux, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_total_superficial_velocity_f32")
      import :: c_int32_t, c_float, rm_error_detail, rm_phases_f32
      real(c_float), value :: x, mass_flux
      type(rm_phases_f32), intent(in) :: phases
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_total_superficial_velocity_f32
  end interface rm_total_superficial_velocity

  ! Tells you how many times the two-phase pressure loss is bigger than the loss of the whole
  ! flow as liquid.
  interface rm_gronnerud_multiplier
    function c_gronnerud_multiplier(x, phases, mass_flux, diameter, g, out, detail &
        ) result(status) &
        bind(c, name="rm_fluidtwophase_gronnerud_multiplier")
      import :: c_int32_t, c_double, rm_error_detail, rm_phases
      real(c_double), value :: x, mass_flux, diameter, g
      type(rm_phases), intent(in) :: phases
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_gronnerud_multiplier
    function c_gronnerud_multiplier_f32(x, phases, mass_flux, diameter, g, out, detail &
        ) result(status) &
        bind(c, name="rm_fluidtwophase_gronnerud_multiplier_f32")
      import :: c_int32_t, c_float, rm_error_detail, rm_phases_f32
      real(c_float), value :: x, mass_flux, diameter, g
      type(rm_phases_f32), intent(in) :: phases
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_gronnerud_multiplier_f32
  end interface rm_gronnerud_multiplier

  ! Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the
  ! Gronnerud method.
  interface rm_gronnerud_gradient
    function c_gronnerud_gradient(x, phases, dp_liquid_only, mass_flux, diameter, g, out, detail &
        ) result(status) &
        bind(c, name="rm_fluidtwophase_gronnerud_gradient")
      import :: c_int32_t, c_double, rm_error_detail, rm_phases
      real(c_double), value :: x, dp_liquid_only, mass_flux, diameter, g
      type(rm_phases), intent(in) :: phases
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_gronnerud_gradient
    function c_gronnerud_gradient_f32(x, phases, dp_liquid_only, mass_flux, diameter, g, out, &
        detail) result(status) &
        bind(c, name="rm_fluidtwophase_gronnerud_gradient_f32")
      import :: c_int32_t, c_float, rm_error_detail, rm_phases_f32
      real(c_float), value :: x, dp_liquid_only, mass_flux, diameter, g
      type(rm_phases_f32), intent(in) :: phases
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_gronnerud_gradient_f32
  end interface rm_gronnerud_gradient

  ! Tells you the pressure change that comes from the flow speeding up, for example when liquid
  ! boils along the pipe.
  interface rm_acceleration_pressure_change
    function c_acceleration_pressure_change(mass_flux, x_in, alpha_in, phases_in, x_out, &
        alpha_out, phases_out, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_acceleration_pressure_change")
      import :: c_int32_t, c_double, rm_error_detail, rm_phases
      real(c_double), value :: mass_flux, x_in, alpha_in, x_out, alpha_out
      type(rm_phases), intent(in) :: phases_in, phases_out
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_acceleration_pressure_change
    function c_acceleration_pressure_change_f32(mass_flux, x_in, alpha_in, phases_in, x_out, &
        alpha_out, phases_out, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_acceleration_pressure_change_f32")
      import :: c_int32_t, c_float, rm_error_detail, rm_phases_f32
      real(c_float), value :: mass_flux, x_in, alpha_in, x_out, alpha_out
      type(rm_phases_f32), intent(in) :: phases_in, phases_out
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_acceleration_pressure_change_f32
  end interface rm_acceleration_pressure_change

  ! Tells you the pressure change that comes from the flow speeding up, when gas and liquid move
  ! at the same speed.
  interface rm_homogeneous_acceleration_pressure_change
    function c_homogeneous_acceleration_pressure_change(mass_flux, x_in, phases_in, x_out, &
        phases_out, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_homogeneous_acceleration_pressure_change")
      import :: c_int32_t, c_double, rm_error_detail, rm_phases
      real(c_double), value :: mass_flux, x_in, x_out
      type(rm_phases), intent(in) :: phases_in, phases_out
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_homogeneous_acceleration_pressure_change
    function c_homogeneous_acceleration_pressure_change_f32(mass_flux, x_in, phases_in, x_out, &
        phases_out, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_homogeneous_acceleration_pressure_change_f32")
      import :: c_int32_t, c_float, rm_error_detail, rm_phases_f32
      real(c_float), value :: mass_flux, x_in, x_out
      type(rm_phases_f32), intent(in) :: phases_in, phases_out
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_homogeneous_acceleration_pressure_change_f32
  end interface rm_homogeneous_acceleration_pressure_change

  ! Tells you the void fraction with a drift-flux estimate that needs only the quality and the
  ! phase properties.
  interface rm_gregory_scott_void_fraction
    function c_gregory_scott_void_fraction(x, phases, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_gregory_scott_void_fraction")
      import :: c_int32_t, c_double, rm_error_detail, rm_phases
      real(c_double), value :: x
      type(rm_phases), intent(in) :: phases
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_gregory_scott_void_fraction
    function c_gregory_scott_void_fraction_f32(x, phases, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_gregory_scott_void_fraction_f32")
      import :: c_int32_t, c_float, rm_error_detail, rm_phases_f32
      real(c_float), value :: x
      type(rm_phases_f32), intent(in) :: phases
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_gregory_scott_void_fraction_f32
  end interface rm_gregory_scott_void_fraction

  ! Tells you the void fraction for a pipe in which the gas moves as big bubbles.
  interface rm_nicklin_wilkes_davidson_void_fraction
    function c_nicklin_wilkes_davidson_void_fraction(x, phases, mass_flux, diameter, g, out, &
        detail) result(status) &
        bind(c, name="rm_fluidtwophase_nicklin_wilkes_davidson_void_fraction")
      import :: c_int32_t, c_double, rm_error_detail, rm_phases
      real(c_double), value :: x, mass_flux, diameter, g
      type(rm_phases), intent(in) :: phases
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_nicklin_wilkes_davidson_void_fraction
    function c_nicklin_wilkes_davidson_void_fraction_f32(x, phases, mass_flux, diameter, g, &
        out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_nicklin_wilkes_davidson_void_fraction_f32")
      import :: c_int32_t, c_float, rm_error_detail, rm_phases_f32
      real(c_float), value :: x, mass_flux, diameter, g
      type(rm_phases_f32), intent(in) :: phases
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_nicklin_wilkes_davidson_void_fraction_f32
  end interface rm_nicklin_wilkes_davidson_void_fraction

  ! Tells you the void fraction with a drift-flux estimate in which the spread of the gas
  ! depends on the density ratio.
  interface rm_dix_void_fraction
    function c_dix_void_fraction(x, phases, sigma, mass_flux, g, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_dix_void_fraction")
      import :: c_int32_t, c_double, rm_error_detail, rm_phases
      real(c_double), value :: x, sigma, mass_flux, g
      type(rm_phases), intent(in) :: phases
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_dix_void_fraction
    function c_dix_void_fraction_f32(x, phases, sigma, mass_flux, g, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_dix_void_fraction_f32")
      import :: c_int32_t, c_float, rm_error_detail, rm_phases_f32
      real(c_float), value :: x, sigma, mass_flux, g
      type(rm_phases_f32), intent(in) :: phases
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_dix_void_fraction_f32
  end interface rm_dix_void_fraction

  ! Tells you the void fraction with a second form of the Rouhani-Axelsson estimate.
  interface rm_rouhani_axelsson_2_void_fraction
    function c_rouhani_axelsson_2_void_fraction(x, phases, sigma, mass_flux, diameter, g, out, &
        detail) result(status) &
        bind(c, name="rm_fluidtwophase_rouhani_axelsson_2_void_fraction")
      import :: c_int32_t, c_double, rm_error_detail, rm_phases
      real(c_double), value :: x, sigma, mass_flux, diameter, g
      type(rm_phases), intent(in) :: phases
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_rouhani_axelsson_2_void_fraction
    function c_rouhani_axelsson_2_void_fraction_f32(x, phases, sigma, mass_flux, diameter, g, &
        out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_rouhani_axelsson_2_void_fraction_f32")
      import :: c_int32_t, c_float, rm_error_detail, rm_phases_f32
      real(c_float), value :: x, sigma, mass_flux, diameter, g
      type(rm_phases_f32), intent(in) :: phases
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_rouhani_axelsson_2_void_fraction_f32
  end interface rm_rouhani_axelsson_2_void_fraction

  ! Tells you the void fraction with a simple guess for the speed difference.
  interface rm_fauske_void_fraction
    function c_fauske_void_fraction(x, phases, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_fauske_void_fraction")
      import :: c_int32_t, c_double, rm_error_detail, rm_phases
      real(c_double), value :: x
      type(rm_phases), intent(in) :: phases
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_fauske_void_fraction
    function c_fauske_void_fraction_f32(x, phases, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_fauske_void_fraction_f32")
      import :: c_int32_t, c_float, rm_error_detail, rm_phases_f32
      real(c_float), value :: x
      type(rm_phases_f32), intent(in) :: phases
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_fauske_void_fraction_f32
  end interface rm_fauske_void_fraction

  ! Tells you the void fraction with a formula that uses only the quality and the density ratio.
  interface rm_huq_loth_void_fraction
    function c_huq_loth_void_fraction(x, phases, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_huq_loth_void_fraction")
      import :: c_int32_t, c_double, rm_error_detail, rm_phases
      real(c_double), value :: x
      type(rm_phases), intent(in) :: phases
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_huq_loth_void_fraction
    function c_huq_loth_void_fraction_f32(x, phases, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_huq_loth_void_fraction_f32")
      import :: c_int32_t, c_float, rm_error_detail, rm_phases_f32
      real(c_float), value :: x
      type(rm_phases_f32), intent(in) :: phases
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_huq_loth_void_fraction_f32
  end interface rm_huq_loth_void_fraction

  ! Tells you the void fraction from the quality, the densities and the viscosities.
  interface rm_baroczy_void_fraction
    function c_baroczy_void_fraction(x, phases, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_baroczy_void_fraction")
      import :: c_int32_t, c_double, rm_error_detail, rm_phases
      real(c_double), value :: x
      type(rm_phases), intent(in) :: phases
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_baroczy_void_fraction
    function c_baroczy_void_fraction_f32(x, phases, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_baroczy_void_fraction_f32")
      import :: c_int32_t, c_float, rm_error_detail, rm_phases_f32
      real(c_float), value :: x
      type(rm_phases_f32), intent(in) :: phases
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_baroczy_void_fraction_f32
  end interface rm_baroczy_void_fraction

  interface rm_thom_void_fraction
    function c_thom_void_fraction(x, gamma, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_thom_void_fraction")
      import :: c_int32_t, c_double, rm_error_detail
      real(c_double), value :: x, gamma
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_thom_void_fraction
    function c_thom_void_fraction_f32(x, gamma, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_thom_void_fraction_f32")
      import :: c_int32_t, c_float, rm_error_detail
      real(c_float), value :: x, gamma
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_thom_void_fraction_f32
  end interface rm_thom_void_fraction

  interface rm_thom_boiling_superheat
    function c_thom_boiling_superheat(heat_flux, pressure, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_thom_boiling_superheat")
      import :: c_int32_t, c_double, rm_error_detail
      real(c_double), value :: heat_flux, pressure
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_thom_boiling_superheat
    function c_thom_boiling_superheat_f32(heat_flux, pressure, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_thom_boiling_superheat_f32")
      import :: c_int32_t, c_float, rm_error_detail
      real(c_float), value :: heat_flux, pressure
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_thom_boiling_superheat_f32
  end interface rm_thom_boiling_superheat

  interface rm_cooper_pool_boiling_htc
    function c_cooper_pool_boiling_htc(p_r, roughness_um, molar_mass, heat_flux, out, &
        detail) result(status) &
        bind(c, name="rm_fluidtwophase_cooper_pool_boiling_htc")
      import :: c_int32_t, c_double, rm_error_detail
      real(c_double), value :: p_r, roughness_um, molar_mass, heat_flux
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_cooper_pool_boiling_htc
    function c_cooper_pool_boiling_htc_f32(p_r, roughness_um, molar_mass, heat_flux, out, &
        detail) result(status) &
        bind(c, name="rm_fluidtwophase_cooper_pool_boiling_htc_f32")
      import :: c_int32_t, c_float, rm_error_detail
      real(c_float), value :: p_r, roughness_um, molar_mass, heat_flux
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_cooper_pool_boiling_htc_f32
  end interface rm_cooper_pool_boiling_htc

  interface rm_chen_enhancement_factor
    function c_chen_enhancement_factor(x_tt, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_chen_enhancement_factor")
      import :: c_int32_t, c_double, rm_error_detail
      real(c_double), value :: x_tt
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_chen_enhancement_factor
    function c_chen_enhancement_factor_f32(x_tt, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_chen_enhancement_factor_f32")
      import :: c_int32_t, c_float, rm_error_detail
      real(c_float), value :: x_tt
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_chen_enhancement_factor_f32
  end interface rm_chen_enhancement_factor

  interface rm_chen_suppression_factor
    function c_chen_suppression_factor(re_tp, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_chen_suppression_factor")
      import :: c_int32_t, c_double, rm_error_detail
      real(c_double), value :: re_tp
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_chen_suppression_factor
    function c_chen_suppression_factor_f32(re_tp, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_chen_suppression_factor_f32")
      import :: c_int32_t, c_float, rm_error_detail
      real(c_float), value :: re_tp
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_chen_suppression_factor_f32
  end interface rm_chen_suppression_factor

  interface rm_nusselt_vertical_condensation_htc
    function c_nusselt_vertical_condensation_htc(rho_liquid, rho_gas, mu_liquid, k_liquid, h_fg, g, &
        length, delta_t, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_nusselt_vertical_condensation_htc")
      import :: c_int32_t, c_double, rm_error_detail
      real(c_double), value :: rho_liquid, rho_gas, mu_liquid, k_liquid, h_fg, g, length, delta_t
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_nusselt_vertical_condensation_htc
    function c_nusselt_vertical_condensation_htc_f32(rho_liquid, rho_gas, mu_liquid, k_liquid, &
        h_fg, g, length, delta_t, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_nusselt_vertical_condensation_htc_f32")
      import :: c_int32_t, c_float, rm_error_detail
      real(c_float), value :: rho_liquid, rho_gas, mu_liquid, k_liquid, h_fg, g, length, delta_t
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_nusselt_vertical_condensation_htc_f32
  end interface rm_nusselt_vertical_condensation_htc

  interface rm_shah_condensation_htc
    function c_shah_condensation_htc(h_liquid, x, p_r, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_shah_condensation_htc")
      import :: c_int32_t, c_double, rm_error_detail
      real(c_double), value :: h_liquid, x, p_r
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_shah_condensation_htc
    function c_shah_condensation_htc_f32(h_liquid, x, p_r, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_shah_condensation_htc_f32")
      import :: c_int32_t, c_float, rm_error_detail
      real(c_float), value :: h_liquid, x, p_r
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_shah_condensation_htc_f32
  end interface rm_shah_condensation_htc

  interface rm_critical_pressure_ratio_leung
    function c_critical_pressure_ratio_leung(w, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_critical_pressure_ratio_leung")
      import :: c_int32_t, c_double, rm_error_detail
      real(c_double), value :: w
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_critical_pressure_ratio_leung
    function c_critical_pressure_ratio_leung_f32(w, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_critical_pressure_ratio_leung_f32")
      import :: c_int32_t, c_float, rm_error_detail
      real(c_float), value :: w
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_critical_pressure_ratio_leung_f32
  end interface rm_critical_pressure_ratio_leung

  interface rm_critical_mass_flux_leung
    function c_critical_mass_flux_leung(w, p0, rho0, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_critical_mass_flux_leung")
      import :: c_int32_t, c_double, rm_error_detail
      real(c_double), value :: w, p0, rho0
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_critical_mass_flux_leung
    function c_critical_mass_flux_leung_f32(w, p0, rho0, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_critical_mass_flux_leung_f32")
      import :: c_int32_t, c_float, rm_error_detail
      real(c_float), value :: w, p0, rho0
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_critical_mass_flux_leung_f32
  end interface rm_critical_mass_flux_leung

  interface rm_critical_slip_ratio_fauske
    function c_critical_slip_ratio_fauske(rho_liquid, rho_gas, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_critical_slip_ratio_fauske")
      import :: c_int32_t, c_double, rm_error_detail
      real(c_double), value :: rho_liquid, rho_gas
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_critical_slip_ratio_fauske
    function c_critical_slip_ratio_fauske_f32(rho_liquid, rho_gas, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_critical_slip_ratio_fauske_f32")
      import :: c_int32_t, c_float, rm_error_detail
      real(c_float), value :: rho_liquid, rho_gas
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_critical_slip_ratio_fauske_f32
  end interface rm_critical_slip_ratio_fauske

  interface rm_critical_slip_ratio_moody
    function c_critical_slip_ratio_moody(rho_liquid, rho_gas, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_critical_slip_ratio_moody")
      import :: c_int32_t, c_double, rm_error_detail
      real(c_double), value :: rho_liquid, rho_gas
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_critical_slip_ratio_moody
    function c_critical_slip_ratio_moody_f32(rho_liquid, rho_gas, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_critical_slip_ratio_moody_f32")
      import :: c_int32_t, c_float, rm_error_detail
      real(c_float), value :: rho_liquid, rho_gas
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_critical_slip_ratio_moody_f32
  end interface rm_critical_slip_ratio_moody

  interface rm_fitting_multiplier_homogeneous
    function c_fitting_multiplier_homogeneous(x, rho_liquid, rho_gas, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_fitting_multiplier_homogeneous")
      import :: c_int32_t, c_double, rm_error_detail
      real(c_double), value :: x, rho_liquid, rho_gas
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_fitting_multiplier_homogeneous
    function c_fitting_multiplier_homogeneous_f32(x, rho_liquid, rho_gas, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_fitting_multiplier_homogeneous_f32")
      import :: c_int32_t, c_float, rm_error_detail
      real(c_float), value :: x, rho_liquid, rho_gas
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_fitting_multiplier_homogeneous_f32
  end interface rm_fitting_multiplier_homogeneous

  interface rm_fitting_multiplier_chisholm
    function c_fitting_multiplier_chisholm(x, rho_liquid, rho_gas, b, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_fitting_multiplier_chisholm")
      import :: c_int32_t, c_double, rm_error_detail
      real(c_double), value :: x, rho_liquid, rho_gas, b
      real(c_double), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_fitting_multiplier_chisholm
    function c_fitting_multiplier_chisholm_f32(x, rho_liquid, rho_gas, b, out, detail) result(status) &
        bind(c, name="rm_fluidtwophase_fitting_multiplier_chisholm_f32")
      import :: c_int32_t, c_float, rm_error_detail
      real(c_float), value :: x, rho_liquid, rho_gas, b
      real(c_float), intent(inout) :: out
      type(rm_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function c_fitting_multiplier_chisholm_f32
  end interface rm_fitting_multiplier_chisholm

contains

  ! The name of the kind of a status, for example invalid_input.
  function rm_error_kind_name(status) result(name)
    integer(c_int32_t), intent(in) :: status
    character(len=:), allocatable :: name
    name = c_text(c_error_kind_name(status))
  end function rm_error_kind_name

  ! The version of the C library.
  function rm_version() result(version)
    character(len=:), allocatable :: version
    version = c_text(c_version())
  end function rm_version

  ! The text of `field` or `reason` of an error detail.
  pure function rm_detail_text(chars) result(text)
    character(kind=c_char), intent(in) :: chars(:)
    character(len=:), allocatable :: text
    integer :: i, n
    n = size(chars)
    do i = 1, size(chars)
      if (chars(i) == c_null_char) then
        n = i - 1
        exit
      end if
    end do
    allocate (character(len=n) :: text)
    do i = 1, n
      text(i:i) = chars(i)
    end do
  end function rm_detail_text

  function c_text(address) result(text)
    type(c_ptr), intent(in) :: address
    character(len=:), allocatable :: text
    character(kind=c_char), pointer :: chars(:)
    if (.not. c_associated(address)) then
      text = ""
      return
    end if
    call c_f_pointer(address, chars, [c_strlen(address)])
    text = rm_detail_text(chars)
  end function c_text

end module ricemath_fluid_twophase
