using RiceMath.FluidTwophase;
using RiceMath.FluidTwophase.Tests;

if (args.Length > 0 && args[0] == "--loader-probe")
{
    try
    {
        Console.WriteLine(FluidTwophase.Version());
    }
    catch (DllNotFoundException e)
    {
        Console.WriteLine(e.Message);
        return 3;
    }

    return 0;
}

ErrorTest.Run();
ThreadTest.Run();
ReplayTest.Run();
UncertainTest.Run();
CoverageTest.Run();
LoaderTest.Run();
return Check.Failures == 0 ? 0 : 1;
