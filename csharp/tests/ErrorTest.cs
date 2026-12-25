using RiceMath.FluidTwophase;

namespace RiceMath.FluidTwophase.Tests;

internal static class ErrorTest
{
    internal static void Run()
    {
        Phases water = FluidTwophase.PhasesNew(1000.0, 1.0, 1.0e-3, 1.0e-5);
        Check.That(water.RhoLiquid == 1000.0 && water.MuGas == 1.0e-5, "PhasesNew gives the four numbers back");
        Check.That(Math.Abs(FluidTwophase.HomogeneousVoidFraction(0.5, water) - 0.999001) < 1e-6, "void fraction of the example");

        var e = Assert.Throws(() => FluidTwophase.HomogeneousVoidFraction(2.0, water));
        Check.That(e.Kind == ErrorKind.InvalidInput, "kind of a bad quality is InvalidInput, got " + e.Kind);
        Check.That(e.InputPosition == 0, "position of a bad quality is 0, got " + e.InputPosition);
        Check.That(e.Field == "x", "field of a bad quality is x, got " + e.Field);
        Check.That(e.Message.Contains("InvalidInput", StringComparison.Ordinal), "message names the kind");

        var p = Assert.Throws(() => FluidTwophase.PhasesNew(-1.0, 1.0, 1.0e-3, 1.0e-5));
        Check.That(p.Kind == ErrorKind.InvalidInput && p.Field.Length > 0, "PhasesNew names the bad field: " + p.Field);

        var f = Assert.Throws(() => FluidTwophase.HomogeneousVoidFraction(float.NaN, FluidTwophase.PhasesNew(1000f, 1f, 1e-3f, 1e-5f)));
        Check.That(f.Kind == ErrorKind.InvalidInput, "f32 NaN is InvalidInput");
        Check.That(FluidTwophase.Version().Length > 0, "Version gives text");
        Check.That(FluidTwophase.ChisholmCTt == 20.0 && FluidTwophase.SmithK == 0.4, "constants of the header");
        Console.WriteLine("ErrorTest done");
    }
}

internal static class Assert
{
    internal static FluidTwophaseException Throws(Action action)
    {
        try
        {
            action();
        }
        catch (FluidTwophaseException e)
        {
            return e;
        }

        Check.That(false, "an exception was expected");
        return new FluidTwophaseException("no exception");
    }
}
