namespace RiceMath.FluidTwophase.Tests;

internal static class Check
{
    private static int failures;

    internal static int Failures => Volatile.Read(ref failures);

    internal static void That(bool condition, string message)
    {
        if (!condition)
        {
            Interlocked.Increment(ref failures);
            Console.Error.WriteLine("FAIL: " + message);
        }
    }

    internal static void Finish(string name) =>
        Console.WriteLine(name + (Failures == 0 ? ": ok" : ": " + Failures + " failure(s) so far"));
}
