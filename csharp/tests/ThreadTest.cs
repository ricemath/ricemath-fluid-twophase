using RiceMath.FluidTwophase;

namespace RiceMath.FluidTwophase.Tests;

internal static class ThreadTest
{
    internal static void Run()
    {
        Phases water = FluidTwophase.PhasesNew(1000.0, 1.0, 1.0e-3, 1.0e-5);
        double expected = FluidTwophase.HomogeneousVoidFraction(0.25, water);
        int bad = 0;
        var threads = new Thread[4];
        for (int t = 0; t < threads.Length; t++)
        {
            threads[t] = new Thread(() =>
            {
                for (int i = 0; i < 20000; i++)
                {
                    if (FluidTwophase.HomogeneousVoidFraction(0.25, water) != expected)
                    {
                        Interlocked.Increment(ref bad);
                    }

                    if (i % 1000 == 0)
                    {
                        try
                        {
                            FluidTwophase.HomogeneousVoidFraction(-1.0, water);
                            Interlocked.Increment(ref bad);
                        }
                        catch (FluidTwophaseException)
                        {
                            // Expected: the bad quality is rejected on each thread.
                        }
                    }
                }
            });
            threads[t].Start();
        }

        foreach (Thread thread in threads)
        {
            thread.Join();
        }

        Check.That(bad == 0, "4 threads agree: " + bad + " differences");
        Console.WriteLine("ThreadTest done");
    }
}
