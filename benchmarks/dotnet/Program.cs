using System.Diagnostics;
using System.Globalization;
using KrabPdfNet;

var documents = args.Select(File.ReadAllText).ToArray();
Console.WriteLine("READY");
while (Console.ReadLine() is { } input)
{
    int index = int.Parse(input, CultureInfo.InvariantCulture);
    long started = Stopwatch.GetTimestamp();
    byte[] pdf = await KrabPdf.RenderAsync(documents[index]);
    double milliseconds = Stopwatch.GetElapsedTime(started).TotalMilliseconds;
    Console.WriteLine($"PDF {milliseconds.ToString("F6", CultureInfo.InvariantCulture)} {Convert.ToBase64String(pdf)}");
}
