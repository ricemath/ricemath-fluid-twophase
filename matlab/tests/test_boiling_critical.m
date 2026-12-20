function test_boiling_critical()
    % TEST_BOILING_CRITICAL Check endpoints, precision and broadcast error details.
    % Copyright (c) 2026 Kevin J. Rice
    assert(ricemath.fluidtwophase.thom_void_fraction([0, 1], 2), [0, 1]);
    assert(ricemath.fluidtwophase.chen_enhancement_factor(25), 1);
    result = ricemath.fluidtwophase.chen_suppression_factor(single([0, 1]));
    assert(isa(result, 'single'));
    assert(result(1), single(1));
    [result, err] = ricemath.fluidtwophase.nusselt_vertical_condensation_htc( ...
                                                                             1000, 1, 0.001, 0.6, 2.2e6, 9.81, 1, 0);
    assert(isempty(result));
    assert(err.field, 'delta_t');
    assert(ricemath.fluidtwophase.fitting_multiplier_chisholm(0, 1000, 1, 2), 1);
end

%!test
%! test_boiling_critical();
