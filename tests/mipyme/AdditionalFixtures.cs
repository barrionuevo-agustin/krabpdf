internal static class AdditionalFixtures
{
    internal static IEnumerable<(string Name, string Template, PrintDetails Model)> Create()
    {
        var date = new DateOnly(2026, 1, 15);
        var timestamp = date.ToDateTime(TimeOnly.MinValue);
        var tenant = new TenantPrintDetails
        {
            FantasyName = "Emisor de prueba", LegalName = "Emisor sintético S.A.", Address = "Calle de prueba 100",
            TaxCondition = "Responsable Inscripto", Document = "00-00000000-0", GrossIncome = "000000000",
            ActivityStartDate = "01/01/2020", EmailAddress = "emisor@example.com", Telephone = "0000-0000"
        };
        var customer = new CustomerPrintDetails
        {
            Customer = "Cliente sintético", Document = "00-00000000-0", TaxCondition = "Responsable Inscripto",
            Address = "Calle de prueba 200", TermsOfSale = "Cuenta corriente"
        };
        var account = new AccountPrintDetails
        {
            Name = customer.Customer, Document = customer.Document, TaxCondition = customer.TaxCondition,
            Address = customer.Address, TermsOfSale = customer.TermsOfSale
        };

        yield return ("quote", "Quote", new QuotePrintDetails
        {
            Tenant = tenant, Customer = account, Code = "PRESUPUESTO-0001", IssueDate = date,
            ExpirationDate = date.AddDays(10), CustomerReference = "REFERENCIA-001", Notes = "Notas del presupuesto",
            Total = 250m, TotalInWords = "doscientos cincuenta",
            Items = [new() { Description = "ART-001 Repuesto de prueba", Quantity = 2m, FinalUnitPrice = 125m, VatTypeDescription = "IVA 21%", Total = 250m }]
        });

        yield return ("purchase-order", "PurchaseOrder", new PurchaseOrderPrintDetails
        {
            Tenant = tenant, Provider = account, Code = "COMPRA-0001", Date = date, Notes = "Notas de compra",
            TotalAmount = 250m, TotalInWords = "doscientos cincuenta", CreatedBy = "Operador de prueba",
            Items = [new() { Product = new() { Sku = "ART-001", Name = "Repuesto de prueba", UnitOfMeasure = "Unidad" }, Quantity = 2m, UnitPrice = 125m }]
        });

        yield return ("dispatch-normal", "DispatchNote", new DispatchNotePrintDetails
        {
            IssuedAt = timestamp, Customer = customer, DeliveryAddress = new("DESTINO DE PRUEBA", "Depósito sintético", null),
            Notes = "Observación del remito", Items = [new() { Description = "ART-001 Repuesto de prueba", Quantity = 2m }]
        });

        var receipt = new PaymentReceiptPrintDetails
        {
            Tenant = tenant, Customer = customer, Code = "RECIBO-0001", Date = timestamp, Notes = "Notas del recibo",
            Total = 200m, TotalInWords = "doscientos", Items = [new() { Description = "COMP-001", Date = timestamp, Amount = 200m }],
            Payments = [new() { Description = "PAGO-001", InstrumentDate = timestamp, Amount = 180m }],
            Withholdings = [new() { Description = "RET-001", WithholdingDate = timestamp, Amount = 20m }]
        };
        yield return ("payment-receipt", "PaymentReceipt", receipt);
        yield return ("void-payment-receipt", "PaymentReceipt", receipt with
        {
            IsVoided = true, VoidReason = "MOTIVO DE ANULACIÓN SINTÉTICO", VoidDate = timestamp.AddDays(1)
        });

        var paymentOrder = new PaymentOrderPrintDetails
        {
            Tenant = tenant, Customer = customer, Code = "PAGO-0001", IssuedOn = date,
            Notes = "Notas de la orden de pago", AuthorizedBy = "Autorizante de prueba", SettledBy = "Operador de prueba",
            Applications = Enumerable.Range(1, 8).Select(index => new PaymentOrderApplicationPrintDetails
                { Code = $"COMP-{index:000}", IssuedOn = date, Amount = 25m }).ToList(),
            Retentions = [new() { Code = "RET-001", RetainedOn = date, Amount = 20m }],
            Payments = [new() { Description = "Cheque sintético", Method = "Cheque", Reference = "CHEQUE-001", PaidOn = date, Amount = 180m }],
            Total = new() { Amount = 200m, InWords = "doscientos" }
        };
        yield return ("payment-order", "PaymentOrder", paymentOrder);
        yield return ("payment-order-long", "PaymentOrder", paymentOrder with
        {
            Applications = Enumerable.Range(1, 25).Select(index => new PaymentOrderApplicationPrintDetails
                { Code = $"COMP-{index:000}", IssuedOn = date, Amount = 8m }).ToList()
        });

        var clinical = new HealthClinicalDocumentPrintDetails
        {
            DocumentTitle = "Receta médica", Reference = "CLINICA-001", IssuedAt = "15/01/2026",
            BusinessName = "Consultorio sintético", PatientName = "Paciente de prueba", PractitionerName = "Profesional de prueba",
            PractitionerLicense = "00000", Sections = [new() { Title = "Indicaciones", Lines = ["INDICACIÓN SINTÉTICA A"] }],
            FooterNotice = "Contenido de prueba sin validez clínica."
        };
        yield return ("clinical", "HealthClinicalDocument", clinical);
        // A 32 × 12 RGB PNG with two colored blocks for the embedded image check.
        yield return ("clinical-logo", "HealthClinicalDocument", clinical with
        {
            LogoDataUri = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAACAAAAAMCAIAAACMdijuAAAAOUlEQVR4nGP8//8/Ay0BCwMDw1brIGKUeh9dB2EoZvcQafr9qSVMDDQGTKMWEAKjFowACxhpXVQAALGODBMjmqKyAAAAAElFTkSuQmCC"
        });
        yield return ("clinical-logo-webp", "HealthClinicalDocument", clinical with
        {
            LogoDataUri = "data:image/webp;base64,UklGRkgAAABXRUJQVlA4TDsAAAAvH8ACABcgFkyU9ufPlYZAIBFOb74FAolXGPu7PP/xrwAUtZECcZpBD+uRrM/9ISCi/xNgcoE+cv4wCQA="
        });
        yield return ("clinical-bundle", "HealthClinicalDocumentBundle", new HealthClinicalDocumentBundlePrintDetails
        {
            Reference = "LOTE-001", PatientName = clinical.PatientName,
            Documents = [clinical, clinical with
            {
                Reference = "CLINICA-002", DocumentTitle = "Indicaciones clínicas",
                Sections = [new() { Title = "Indicaciones", Lines = ["INDICACIÓN SINTÉTICA B"] }]
            }]
        });
    }
}
