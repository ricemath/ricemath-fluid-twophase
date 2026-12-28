Imports System.Globalization
Imports System.IO
Imports RiceMath.FluidTwophase

' Tests of the Visual Basic calls of the assembly. One function of each form is replayed:
' numbers only, Single, a Phases structure, measured numbers, arrays and one rejected input.
Module Program
    Private failures As Integer

    Private Sub Check(condition As Boolean, message As String)
        If Not condition Then
            failures += 1
            Console.Error.WriteLine("FAIL: " & message)
        End If
    End Sub

    Private Function Real(bits As String) As Double
        Return BitConverter.Int64BitsToDouble(Long.Parse(bits, NumberStyles.HexNumber, CultureInfo.InvariantCulture))
    End Function

    Private Function Num(text As String) As Double
        Return Double.Parse(text, CultureInfo.InvariantCulture)
    End Function

    Private Function Close(a As Double, b As Double) As Boolean
        Return Math.Abs(a - b) <= 1.0E-9 * Math.Max(1.0, Math.Abs(b))
    End Function

    ' Index of each replayed function in the stream: 0 HomogeneousVoidFraction (x, phases), 47 ThomVoidFraction (x, gamma).
    Private Function Call64(index As Integer, v As Double()) As Double
        If index = 0 Then
            Return FluidTwophase.HomogeneousVoidFraction(v(0), FluidTwophase.PhasesNew(v(1), v(2), v(3), v(4)))
        End If
        Return FluidTwophase.ThomVoidFraction(v(0), v(1))
    End Function

    Private Function Call32(index As Integer, v As Double()) As Single
        If index = 0 Then
            Dim p As PhasesF32 = FluidTwophase.PhasesNew(CSng(v(1)), CSng(v(2)), CSng(v(3)), CSng(v(4)))
            Return FluidTwophase.HomogeneousVoidFraction(CSng(v(0)), p)
        End If
        Return FluidTwophase.ThomVoidFraction(CSng(v(0)), CSng(v(1)))
    End Function

    Private Sub Replay(path As String)
        Dim compared As Integer = 0
        Dim errors As Integer = 0
        For Each line As String In File.ReadLines(path)
            If line.StartsWith("END ", StringComparison.Ordinal) Then Continue For
            Dim c As String() = line.Split(ControlChars.Tab)
            Dim index As Integer = Integer.Parse(c(2), CultureInfo.InvariantCulture)
            If index <> 0 AndAlso index <> 47 Then Continue For
            Dim single32 As Boolean = (c(1) = "f32")
            Dim v As Double() = c(4).Split(" "c).Select(AddressOf Real).ToArray()
            Dim status As Long = Long.Parse(c(6), CultureInfo.InvariantCulture)
            Dim field As String = If(c(7) = "-", String.Empty, c(7))
            Dim got As Double = 0.0
            Dim gotBits As Long = 0
            Dim thrown As FluidTwophaseException = Nothing
            Try
                If single32 Then
                    gotBits = BitConverter.SingleToInt32Bits(Call32(index, v))
                Else
                    gotBits = BitConverter.DoubleToInt64Bits(Call64(index, v))
                End If
            Catch e As FluidTwophaseException
                thrown = e
            End Try
            If status <> 0 Then
                errors += 1
                Check(thrown IsNot Nothing, c(3) & ": an error was expected")
                If thrown IsNot Nothing Then
                    Check(CLng(thrown.Kind) = (status And &HFFL) AndAlso thrown.InputPosition = CInt(status >> 8) - 1 AndAlso thrown.Field = field,
                          c(3) & ": kind, position and field of the error")
                End If
            Else
                Check(thrown Is Nothing, c(3) & ": no error was expected")
                If thrown Is Nothing AndAlso c(5) <> "-" Then
                    got = Real(c(5))
                    Dim want As Long = If(single32, CLng(BitConverter.SingleToInt32Bits(CSng(got))), BitConverter.DoubleToInt64Bits(got))
                    Check(gotBits = want, c(3) & " " & c(1) & ": the result bits differ")
                End If
            End If
            compared += 1
        Next
        Check(compared > 10, "rows replayed: " & compared)
        Console.WriteLine("replay: " & compared & " rows, " & errors & " rejected")
    End Sub

    Private Sub Measure(root As String)
        Dim rows As Integer = 0
        For Each line As String In File.ReadLines(Path.Combine(root, "tests/data/uncertain_reference.tsv"))
            Dim f As String() = line.Split(ControlChars.Tab)
            If f(0) <> "thom_void_fraction" Then Continue For
            Dim x As Double = Num(f(2))
            Dim gamma As Double = Num(f(3))
            Dim sx As Double = Math.Abs(x * 0.01)
            Dim sg As Double = Math.Abs(gamma * 0.01)
            Dim r As MeasuredResult = FluidTwophase.ThomVoidFraction(New Measured(x, sx), New Measured(gamma, sg))
            Dim gx As Double = Num(f(5))
            Dim gg As Double = Num(f(6))
            Dim sd As Double = Math.Sqrt((gx * sx) * (gx * sx) + (gg * sg) * (gg * sg))
            Check(Close(r.Value, Num(f(4))), "measured value " & r.Value)
            Check(Close(r.StdDev, sd), "measured std dev " & r.StdDev)
            Check(Close(r.Gradient(0), gx) AndAlso Close(r.Gradient(1), gg), "measured gradient")
            Dim p As MeasuredResult = FluidTwophase.ThomVoidFractionPropagate(New Double() {x, gamma}, New Double() {sx, sg}, Nothing)
            Check(BitConverter.DoubleToInt64Bits(p.Value) = BitConverter.DoubleToInt64Bits(r.Value) AndAlso Close(p.StdDev, r.StdDev), "array form equals the measured form")
            rows += 1
        Next
        Check(rows >= 2, "reference rows: " & rows)
        Dim near As MeasuredResult = FluidTwophase.ThomVoidFraction(New Measured(0.99, 0.01), Measured.Exact(20.0))
        Check(near.Warnings.Any(Function(w) w.Name = "near_limit" AndAlso w.Input = "x"), "near_limit names the input x")
        Console.WriteLine("measured: " & rows & " rows")
    End Sub

    Private Sub Rejected()
        Dim water As Phases = FluidTwophase.PhasesNew(1000.0, 1.0, 0.001, 0.00001)
        Try
            FluidTwophase.HomogeneousVoidFraction(2.0, water)
            Check(False, "a quality of 2 must be rejected")
        Catch e As FluidTwophaseException
            Check(e.Kind = ErrorKind.InvalidInput, "kind is InvalidInput, got " & e.Kind.ToString())
            Check(e.Field = "x", "field is x, got " & e.Field)
            Check(e.InputPosition = 0, "position is 0")
        End Try
        Console.WriteLine("rejected input: done")
    End Sub

    Private Sub PageNames(readme As String)
        Dim names As New HashSet(Of String)(GetType(FluidTwophase).GetMethods().Select(Function(m) m.Name))
        Dim count As Integer = 0
        For Each line As String In File.ReadLines(readme)
            If line.StartsWith("### ", StringComparison.Ordinal) Then
                Dim name As String = line.Substring(4).Trim()
                Check(names.Contains(name), "the page names " & name & ", the assembly has no such function")
                count += 1
            End If
        Next
        Check(count > 40, "function names on the page: " & count)
        Console.WriteLine("page: " & count & " function names exist")
    End Sub

    Function Main(args As String()) As Integer
        Dim results As String = Environment.GetEnvironmentVariable("RICEMATH_FLUID_TWOPHASE_RESULTS")
        Dim readme As String = Environment.GetEnvironmentVariable("RICEMATH_FLUID_TWOPHASE_README")
        Check(Not String.IsNullOrEmpty(results) AndAlso Not String.IsNullOrEmpty(readme), "the two environment variables are set")
        If failures = 0 Then
            Replay(results)
            Measure(Path.GetDirectoryName(Path.GetDirectoryName(readme)))
            Rejected()
            PageNames(readme)
        End If
        Console.WriteLine(If(failures = 0, "vb tests: ok", "vb tests: " & failures & " failure(s)"))
        Return If(failures = 0, 0, 1)
    End Function
End Module
