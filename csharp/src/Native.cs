using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.FluidTwophase;

internal static partial class Native
{
    internal const string LibraryVariable = "RICEMATH_FLUID_TWOPHASE_LIB";

    static Native()
    {
        NativeLibrary.SetDllImportResolver(typeof(Native).Assembly, Resolve);
    }

    internal static string ExpectedFileName =>
        OperatingSystem.IsWindows() ? "ricemath_fluid_twophase_capi.dll"
        : OperatingSystem.IsMacOS() ? "libricemath_fluid_twophase_capi.dylib"
        : "libricemath_fluid_twophase_capi.so";

    private static string RuntimeFolder()
    {
        string os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        string arch = RuntimeInformation.ProcessArchitecture == Architecture.Arm64 ? "arm64" : "x64";
        return os + "-" + arch;
    }

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? searchPath)
    {
        if (name != Lib)
        {
            return IntPtr.Zero;
        }

        string? fromVariable = Environment.GetEnvironmentVariable(LibraryVariable);
        if (!string.IsNullOrEmpty(fromVariable) && NativeLibrary.TryLoad(fromVariable, out IntPtr handle))
        {
            return handle;
        }

        string packaged = Path.Combine(AppContext.BaseDirectory, "runtimes", RuntimeFolder(), "native", ExpectedFileName);
        if (File.Exists(packaged) && NativeLibrary.TryLoad(packaged, out handle))
        {
            return handle;
        }

        if (NativeLibrary.TryLoad(ExpectedFileName, assembly, searchPath, out handle))
        {
            return handle;
        }

        throw new DllNotFoundException(
            "The C library was not found. Set the environment variable " + LibraryVariable
            + " to the full path of the file " + ExpectedFileName + ".");
    }
}
