import { CodeXml, Terminal } from 'lucide-react';
import { useState } from 'react';
import { textFor, type Locale } from '../../i18n';
import CopyButton from './CopyButton';
import TabList from './TabList';

const tabs = [
  { id: 'rust', label: 'Rust' },
  { id: 'cli', label: 'CLI' },
  { id: 'dotnet', label: '.NET' },
  { id: 'rest', label: 'REST' },
  { id: 'grpc', label: 'gRPC' },
] as const;

type Integration = typeof tabs[number]['id'];

interface CodeBlock {
  title: string;
  language: 'shell' | 'rust' | 'csharp';
  code: string;
}

function integrationExamples(locale: Locale): Record<Integration, { instructions: string; blocks: CodeBlock[] }> {
  const text = textFor(locale);
  const file = text('factura', 'invoice');
  const server: CodeBlock = {
    title: text('Arrancar el servidor', 'Start the server'),
    language: 'shell',
    code: 'cargo run --locked -p krabpdf-server',
  };

  return {
    rust: {
      instructions: text('En el repositorio de KrabPdf, guarda el ejemplo en examples/render_factura.rs y deja factura.html en la raíz.', 'In the KrabPdf repository, save this example as examples/render_invoice.rs and place invoice.html in the repository root.'),
      blocks: [
        {
          title: `examples/render_${file}.rs`,
          language: 'rust',
          code: `use krabpdf::{render, RenderOptions};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let html = std::fs::read_to_string("${file}.html")?;
    let pdf = render(&html, &RenderOptions::default())?;
    std::fs::write("${file}.pdf", pdf).map_err(Into::into)
}`,
        },
        { title: text('Ejecutar el ejemplo', 'Run the example'), language: 'shell', code: `cargo run --locked --example render_${file}` },
      ],
    },
    cli: {
      instructions: text('Instala el binario desde la raíz del repositorio con Rust 1.101 o posterior. Ejecuta el segundo comando donde tengas factura.html.', 'Install the binary from the repository root using Rust 1.101 or later. Run the second command from the directory containing invoice.html.'),
      blocks: [
        { title: text('Instalar la CLI', 'Install the CLI'), language: 'shell', code: 'cargo install --locked --path .' },
        { title: text('Generar el PDF', 'Generate the PDF'), language: 'shell', code: `krabpdf render ${file}.html ${file}.pdf` },
      ],
    },
    dotnet: {
      instructions: text('Guarda KrabPdf.0.1.0-alpha.3.nupkg de la publicación en la carpeta nuget de tu proyecto .NET 8 o posterior.', 'Save KrabPdf.0.1.0-alpha.3.nupkg from the release in the nuget directory of your .NET 8 or later project.'),
      blocks: [
        {
          title: text('Instalar el paquete NuGet', 'Install the NuGet package'),
          language: 'shell',
          code: 'dotnet add package KrabPdf --version 0.1.0-alpha.3 --source ./nuget',
        },
        {
          title: 'Program.cs',
          language: 'csharp',
          code: `using KrabPdfNet;

string html = await File.ReadAllTextAsync("${file}.html");
byte[] pdf = await KrabPdf.RenderAsync(html);
await File.WriteAllBytesAsync("${file}.pdf", pdf);`,
        },
      ],
    },
    rest: {
      instructions: text('Arranca el servidor desde el repositorio y ejecuta la petición en una terminal Bash. La respuesta se guarda en factura.pdf.', 'Start the server from the repository and send the request in a Bash terminal. The response is saved as invoice.pdf.'),
      blocks: [
        server,
        {
          title: text('Enviar la petición HTTP', 'Send the HTTP request'),
          language: 'shell',
          code: String.raw`curl --fail-with-body \
  --header 'Content-Type: application/json' \
  --data-binary '{"html":"<!doctype html><h1>${text('Factura', 'Invoice')}</h1>"}' \
  --output ${file}.pdf \
  http://127.0.0.1:8080/v1/render`,
        },
      ],
    },
    grpc: {
      instructions: text('Deja factura.html en la raíz del repositorio y ejecuta el cliente de ejemplo en otra terminal. El cliente guarda los bytes de la respuesta en factura.pdf.', 'Place invoice.html in the repository root and run the example client in another terminal. The client saves the response bytes as invoice.pdf.'),
      blocks: [
        server,
        {
          title: text('Llamar a Renderer/Render', 'Call Renderer/Render'),
          language: 'shell',
          code: `cargo run --locked -p krabpdf-server --example render_grpc -- http://127.0.0.1:8080 ${file}.html ${file}.pdf`,
        },
      ],
    },
  };
}

const codeTokens = /("[^"]*"|'[^']*'|\b(?:use|fn|let|dyn|using|string|byte|await|cargo|krabpdf|curl|dotnet)\b)/g;

function ExampleBlock({ title, language, code, locale }: CodeBlock & { locale: Locale }) {
  const isCommand = language === 'shell';
  const text = textFor(locale);
  const Icon = isCommand ? Terminal : CodeXml;

  return (
    <div className="integration-block" role="group" aria-label={title}>
      <div className="tool-bar integration-toolbar">
        <span className="tool-label"><Icon size={15} strokeWidth={1.5} aria-hidden="true" />{title}</span>
        <CopyButton value={code} label={isCommand ? text('Copiar comando', 'Copy command') : text('Copiar código', 'Copy code')} locale={locale} />
      </div>
      <pre className="integration-code"><code>{code.split('\n').map((line, index) => (
        <span className="integration-line" key={index}>
          <span className="integration-number" aria-hidden="true">{index + 1}</span>
          <span>{line.split(codeTokens).map((token, part) => part % 2 === 0 ? token : (
            <span className={/^["']/.test(token) ? 'syntax-string' : 'syntax-tag'} key={part}>{token}</span>
          ))}</span>
        </span>
      ))}</code></pre>
    </div>
  );
}

export default function IntegrationExamples({ locale }: { locale: Locale }) {
  const [active, setActive] = useState<Integration>('rust');
  const text = textFor(locale);
  const example = integrationExamples(locale)[active];

  return (
    <div className="integration-card app-frame" id="integracion">
      <TabList tabs={tabs} active={active} onChange={setActive} label={text('Formas de integrar KrabPdf', 'Ways to integrate KrabPdf')} prefix="integration" className="integration-tabs" />
      {tabs.map(({ id }) => (
        <div key={id} role="tabpanel" id={`integration-panel-${id}`} aria-labelledby={`integration-tab-${id}`} hidden={active !== id}>
          {active === id && <>
            <p className="integration-instructions">{example.instructions}</p>
            {example.blocks.map(block => <ExampleBlock key={block.title} {...block} locale={locale} />)}
          </>}
        </div>
      ))}
    </div>
  );
}
