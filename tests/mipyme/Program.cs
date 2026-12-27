global using Kernel.Contracts.DTO.Print;

using System.Globalization;
using PuppeteerSharp;
using PuppeteerSharp.Media;
using Razor.Templating.Core;

if (args.Length is < 1 or > 2)
{
    Console.Error.WriteLine("Usage: MipymeFixtures <output-directory> [reference-chromium-executable]");
    return 2;
}

CultureInfo.CurrentCulture = CultureInfo.GetCultureInfo("es-AR");
var output = Directory.CreateDirectory(args[0]);
var services = new ServiceCollection().AddLogging();
services.AddRazorTemplating();
await using var provider = services.BuildServiceProvider();
var razor = provider.GetRequiredService<IRazorTemplateEngine>();

await using var browser = args.Length == 2
    ? await Puppeteer.LaunchAsync(new LaunchOptions { ExecutablePath = args[1], Headless = true })
    : null;

await WriteFixture("invoice-long", "Invoice", CreateInvoice("A", 65));
await WriteFixture("invoice-consumer", "Invoice", CreateInvoice("B", 1));
await WriteFixture("dispatch-calibrated", "CalibratedDispatchNote", CreateDispatch(0m, 0m, 1m));
await WriteFixture("dispatch-transformed", "CalibratedDispatchNote", CreateDispatch(2m, 3m, 0.96m));
return 0;

async Task WriteFixture(string filename, string template, PrintDetails model)
{
    var html = await razor.RenderAsync($"/Templates/{template}.cshtml", model);
    await File.WriteAllTextAsync(Path.Combine(output.FullName, filename + ".html"), html);

    if (browser is null)
        return;

    await using var page = await browser.NewPageAsync();
    await page.SetContentAsync(html, new NavigationOptions { WaitUntil = [WaitUntilNavigation.DOMContentLoaded] });
    if (model is InvoicePrintDetails)
    {
        await page.WaitForSelectorAsync("#ready-for-print");
        var geometry = await page.EvaluateFunctionAsync<string>("""
            () => JSON.stringify({
                header: document.getElementById('page-header').offsetHeight,
                footer: document.getElementById('page-footer').offsetHeight,
                summary: document.getElementById('summary').offsetHeight,
                pages: [...document.querySelectorAll('#table-container > div')].map(page => ({
                    id: page.id, height: page.offsetHeight,
                    table: page.querySelector('table').offsetHeight,
                    rows: [...page.querySelectorAll('tbody tr')].map(row => row.offsetHeight)
                }))
            }, null, 2)
            """);
        await File.WriteAllTextAsync(Path.Combine(output.FullName, filename + ".chromium-layout.json"), geometry);
    }

    var options = model is CalibratedDispatchNotePrintDetails dispatch
        ? new PdfOptions
        {
            Width = FormattableString.Invariant($"{dispatch.Page.WidthMm}mm"),
            Height = FormattableString.Invariant($"{dispatch.Page.HeightMm}mm"),
            PreferCSSPageSize = true,
            OmitBackground = true,
            MarginOptions = new() { Top = "0mm", Right = "0mm", Bottom = "0mm", Left = "0mm" }
        }
        : new PdfOptions { Format = PaperFormat.A4, PrintBackground = true };

    await page.PdfAsync(Path.Combine(output.FullName, filename + ".chromium.pdf"), options);
}

static InvoicePrintDetails CreateInvoice(string letter, int rowCount)
{
    var issued = new DateTime(2026, 1, 15);
    var items = Enumerable.Range(1, rowCount).Select(index => new InvoiceItemPrintDetails
    {
        Quantity = 1,
        Description = index % 4 == 0
            ? $"ART-{index:000} Repuesto de prueba con una descripción suficientemente larga para que ocupe varias líneas dentro de la tabla de la factura."
            : $"ART-{index:000} Repuesto de prueba",
        UnitPrice = 100m,
        Subtotal = 100m,
        Tax = 21m,
        TaxDescription = "IVA 21%",
        TaxTotal = 21m,
        Total = 121m
    }).ToList();

    return new InvoicePrintDetails
    {
        Number = "0001-00000001",
        IssueDate = issued,
        Notes = "Factura sintética para pruebas de impresión.",
        SubTotal = items.Sum(item => item.Subtotal),
        TaxTotal = items.Sum(item => item.TaxTotal),
        Total = items.Sum(item => item.Total),
        TotalInWords = rowCount == 1 ? "ciento veintiuno" : "siete mil ochocientos sesenta y cinco",
        Cae = "00000000000000",
        CaeDueDate = issued.AddDays(10),
        QrCodeText = "https://example.com/krabpdf/test-invoice",
        RelatedInvoices = "",
        Tenant = new TenantPrintDetails
        {
            FantasyName = "Emisor de prueba",
            LegalName = "Emisor sintético S.A.",
            Address = "Calle de prueba 100",
            TaxCondition = "Responsable Inscripto",
            Document = "00-00000000-0",
            GrossIncome = "000000000",
            ActivityStartDate = "01/01/2020",
            EmailAddress = "emisor@example.com",
            Telephone = "0000-0000"
        },
        Type = new() { Letter = letter, Code = letter == "A" ? "01" : "06", Description = "Factura" },
        Customer = new()
        {
            Customer = "Cliente sintético",
            Document = "00-00000000-0",
            TaxCondition = letter == "A" ? "Responsable Inscripto" : "Consumidor Final",
            Address = "Calle de prueba 200",
            TermsOfSale = "Cuenta corriente"
        },
        Items = items
    };
}

static CalibratedDispatchNotePrintDetails CreateDispatch(decimal offsetX, decimal offsetY, decimal scale) => new()
{
    Page = new() { WidthMm = 190m, HeightMm = 150m, OffsetXMm = offsetX, OffsetYMm = offsetY, Scale = scale },
    Elements =
    [
        new()
        {
            Type = PhysicalPrintElementType.SingleLine,
            Value = "MARCA DE CALIBRACIÓN",
            XMm = 20m, YMm = 30m, WidthMm = 100m, HeightMm = 9m,
            FontSizePt = 12m, FontWeight = PhysicalPrintFontWeight.Normal, Alignment = PhysicalPrintAlignment.Left
        },
        new()
        {
            Type = PhysicalPrintElementType.ProductTable,
            XMm = 20m, YMm = 65m, WidthMm = 134m, HeightMm = 38m,
            FontSizePt = 10m, FontWeight = PhysicalPrintFontWeight.Normal, Alignment = PhysicalPrintAlignment.Left,
            Table = new()
            {
                HeaderHeightMm = 7m,
                RowHeightMm = 8m,
                Columns = [new() { Header = "Cantidad", WidthMm = 24m }, new() { Header = "Descripción", WidthMm = 110m }],
                Rows = [new() { Values = ["2", "ART-001 Repuesto de prueba"] }, new() { Values = ["1", "ART-002 Filtro de prueba"] }]
            }
        }
    ]
};
