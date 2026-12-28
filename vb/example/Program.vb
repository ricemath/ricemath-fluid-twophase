Imports System.Globalization
Imports RiceMath.FluidTwophase

Module Example
    Sub Main()
        Dim water As Phases = FluidTwophase.PhasesNew(1000.0, 1.0, 0.001, 0.00001)
        Dim alpha As Double = FluidTwophase.HomogeneousVoidFraction(0.5, water)
        Console.WriteLine(alpha.ToString("F6", CultureInfo.InvariantCulture))
    End Sub
End Module
