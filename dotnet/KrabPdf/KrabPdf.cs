using System.Runtime.InteropServices;
using System.Text;
using System.Text.Json;

namespace KrabPdfNet;

public sealed record PaperSize(float WidthMm, float HeightMm);

public sealed record PageMargins(float TopMm, float RightMm, float BottomMm, float LeftMm);

public sealed record PageFooter(string Text, string? PageNumberFormat = null);

public sealed record RenderOptions
{
    public bool JavaScript { get; init; } = true;
    public string? ReadySelector { get; init; }
    public ulong TimeoutMs { get; init; } = 30_000;
    public PaperSize? PaperSize { get; init; }
    public PageMargins? Margins { get; init; }
    public PageFooter? Footer { get; init; }
}

public sealed class KrabPdfException(string message) : Exception(message);

public static partial class KrabPdf
{
    private const int MaxHtmlBytes = 4 * 1024 * 1024;
    private const string NativeLibrary = "krabpdf_native";
    private static readonly JsonSerializerOptions JsonOptions = new(JsonSerializerDefaults.Web);

    public static Task<byte[]> RenderAsync(string html, RenderOptions? options = null, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(html);
        if (Encoding.UTF8.GetByteCount(html) > MaxHtmlBytes)
            throw new ArgumentOutOfRangeException(nameof(html), "HTML exceeds the input size limit.");

        return Task.Run(() => Render(html, options ?? new(), cancellationToken), cancellationToken);
    }

    private static unsafe byte[] Render(string html, RenderOptions options, CancellationToken cancellationToken)
    {
        cancellationToken.ThrowIfCancellationRequested();
        byte[] source = Encoding.UTF8.GetBytes(html);
        byte[] settings = JsonSerializer.SerializeToUtf8Bytes(options, JsonOptions);
        nint token = CancellationNew();
        try
        {
            using var registration = cancellationToken.Register(() => CancellationCancel(token));
            fixed (byte* htmlPointer = source, optionsPointer = settings)
            {
                int status = NativeRender(htmlPointer, (nuint)source.Length, optionsPointer, (nuint)settings.Length, token, out var output);
                try
                {
                    cancellationToken.ThrowIfCancellationRequested();
                    if (status == 2)
                        throw new OperationCanceledException(cancellationToken);
                    int count = checked((int)output.Length);
                    var result = new ReadOnlySpan<byte>((void*)output.Data, count);
                    if (status != 0)
                        throw new KrabPdfException(Encoding.UTF8.GetString(result));
                    return result.ToArray();
                }
                finally
                {
                    FreeBuffer(output);
                }
            }
        }
        finally
        {
            CancellationFree(token);
        }
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct NativeBuffer
    {
        public nint Data;
        public nuint Length;
    }

    [LibraryImport(NativeLibrary, EntryPoint = "krabpdf_render")]
    private static unsafe partial int NativeRender(byte* html, nuint htmlLength, byte* options, nuint optionsLength, nint cancellation, out NativeBuffer output);

    [LibraryImport(NativeLibrary, EntryPoint = "krabpdf_buffer_free")]
    private static partial void FreeBuffer(NativeBuffer buffer);

    [LibraryImport(NativeLibrary, EntryPoint = "krabpdf_cancellation_new")]
    private static partial nint CancellationNew();

    [LibraryImport(NativeLibrary, EntryPoint = "krabpdf_cancellation_cancel")]
    private static partial void CancellationCancel(nint token);

    [LibraryImport(NativeLibrary, EntryPoint = "krabpdf_cancellation_free")]
    private static partial void CancellationFree(nint token);
}
