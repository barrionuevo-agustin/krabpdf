using KrabPdfNet;

if (args.Length != 2)
    throw new ArgumentException("Pass an input HTML path and an output PDF path.");

var html = await File.ReadAllTextAsync(args[0]);
var pdf = await KrabPdf.RenderAsync(html, new RenderOptions { ReadySelector = "#ready-for-print" });
if (!pdf.AsSpan().StartsWith("%PDF-"u8))
    throw new InvalidDataException("The NuGet renderer did not return a PDF.");
await File.WriteAllBytesAsync(args[1], pdf);

try
{
    await KrabPdf.RenderAsync("<script>throw new Error('test failure')</script>");
    throw new InvalidOperationException("The managed API accepted a failed script.");
}
catch (KrabPdfException error) when (error.Message.Contains("test failure", StringComparison.Ordinal))
{
    Console.WriteLine("Script errors reach the managed caller.");
}

using var cancellation = new CancellationTokenSource(TimeSpan.FromMilliseconds(250));
try
{
    await KrabPdf.RenderAsync("<script>while (true) {}</script>", cancellationToken: cancellation.Token);
    throw new InvalidOperationException("Native rendering did not honour cancellation.");
}
catch (OperationCanceledException) when (cancellation.IsCancellationRequested)
{
    Console.WriteLine("Cancellation reached the native renderer.");
}

Console.WriteLine($"Rendered {pdf.Length} PDF bytes from the installed package.");
