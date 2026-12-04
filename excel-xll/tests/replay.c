/* Independent native-stream ID order; missing UDF rows must name the C export. */
static const char *const replay_names[] = {
    "homogeneous_void_fraction",
    "homogeneous_density",
    "mcadams_viscosity",
    "lockhart_martinelli_xtt",
    "slip_void_fraction",
    "zivi_void_fraction",
    "chisholm_void_fraction",
    "smith_void_fraction",
    "armand_void_fraction",
    "lockhart_martinelli_void_fraction",
    "martinelli_parameter",
    "chisholm_liquid_multiplier",
    "chisholm_gas_multiplier",
    "lockhart_martinelli_gradient",
    "equilibrium_quality",
    "two_phase_froude_number",
    "two_phase_weber_number",
    "friction_gradient",
    "muller_steinhagen_heck_gradient",
    "superficial_gas_velocity",
    "superficial_liquid_velocity",
    "slip_quality",
    "slip_ratio",
    "friedel_multiplier",
    "void_weighted_density",
    "momentum_density",
    "hydrostatic_gradient",
    "gas_velocity",
    "liquid_velocity",
    "drift_flux_void_fraction",
    "rouhani_axelsson_void_fraction",
    "chisholm_b_coefficient",
    "chisholm_b_multiplier",
    "chisholm_b_gradient",
    "drift_flux_quality",
    "total_superficial_velocity",
    "fauske_void_fraction",
    "huq_loth_void_fraction",
    "baroczy_void_fraction",
    "gronnerud_multiplier",
    "gronnerud_gradient",
    "gregory_scott_void_fraction",
    "nicklin_wilkes_davidson_void_fraction",
    "dix_void_fraction",
    "rouhani_axelsson_2_void_fraction",
    "acceleration_pressure_change",
    "homogeneous_acceleration_pressure_change",
};
static unsigned replay_coverage(HMODULE library) {
    unsigned missing = 0;
    for (unsigned i = 0; i < sizeof replay_names / sizeof replay_names[0]; ++i) {
        char symbol[128]; (void)snprintf(symbol, sizeof symbol, "xll_%s", replay_names[i]);
        if (GetProcAddress(library, symbol) == NULL) {
            fprintf(stderr, "Missing UDF for rm_fluidtwophase_%s\n", replay_names[i]); ++missing;
        }
    }
    return missing;
}
