import { CodeXml, Terminal } from 'lucide-react';
import { useState } from 'react';
import { guidePath, textFor, type Locale } from '../../i18n';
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
  const file = 'hello';
  const server: CodeBlock = {
    title: text('Iniciar el servidor', 'Start the server'),
    language: 'shell',
    code: 'cargo run --locked -p krabpdf-server',
  };

  return {
    rust: {
      instructions: text('Guardá el código en examples/hello.rs y el HTML en la raíz del repositorio.', 'Save the code in examples/hello.rs and the HTML in the repository root.'),
      blocks: [
        {
          title: 'examples/hello.rs',
          language: 'rust',
          code: `use krabpdf::{RenderOptions, render};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let html = std::fs::read_to_string("${file}.html")?;
    let pdf = render(&html, &RenderOptions::default())?;
    std::fs::write("${file}.pdf", pdf)?;
    Ok(())
}`,
        },
        { title: text('Ejecutar el ejemplo', 'Run the example'), language: 'shell', code: 'cargo run --locked --example hello' },
      ],
    },
    cli: {
      instructions: text('Con el binario instalado en PATH, ejecutá el comando en la carpeta de hello.html.', 'With the binary on PATH, run the command in the directory containing hello.html.'),
      blocks: [
        { title: text('Generar el PDF', 'Generate the PDF'), language: 'shell', code: `krabpdf render ${file}.html ${file}.pdf` },
      ],
    },
    dotnet: {
      instructions: text('Instalá el paquete desde la carpeta de tu proyecto .NET 8 o posterior.', 'Install the package from your .NET 8 or later project directory.'),
      blocks: [
        {
          title: text('Instalar el paquete NuGet', 'Install the NuGet package'),
          language: 'shell',
          code: 'dotnet add package KrabPdf --version 0.1.0-alpha.6',
        },
        {
          title: 'Program.cs',
          language: 'csharp',
          code: `using KrabPdfNet;

string html = "<!doctype html><h1>${text('Hola, KrabPdf', 'Hello, KrabPdf')}</h1>";
byte[] pdf = await KrabPdf.RenderAsync(html);
await File.WriteAllBytesAsync("${file}.pdf", pdf);`,
        },
      ],
    },
    rest: {
      instructions: text('Iniciá el servidor desde el repositorio y ejecutá la petición en otra terminal Bash.', 'Start the server from the repository and send the request in a separate Bash terminal.'),
      blocks: [
        server,
        {
          title: text('Enviar la petición HTTP', 'Send the HTTP request'),
          language: 'shell',
          code: String.raw`curl --fail-with-body \
  --header 'Content-Type: application/json' \
  --data-binary '{"html":"<!doctype html><h1>${text('Hola, KrabPdf', 'Hello, KrabPdf')}</h1>"}' \
  --output ${file}.pdf \
  http://127.0.0.1:8080/v1/render`,
        },
      ],
    },
    grpc: {
      instructions: text('Guardá hello.html en la raíz del repositorio. Iniciá el servidor y ejecutá el cliente en otra terminal.', 'Save hello.html in the repository root. Start the server and run the client in a separate terminal.'),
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
  const [active, setActive] = useState<Integration>('cli');
  const text = textFor(locale);
  const example = integrationExamples(locale)[active];
  const paths = {
    rust: guidePath(locale, 'getting-started') + '#rust',
    cli: guidePath(locale, 'cli'),
    dotnet: guidePath(locale, 'dotnet'),
    rest: guidePath(locale, 'server') + '#rest',
    grpc: guidePath(locale, 'server') + '#grpc',
  };
  const sample = guidePath(locale, 'getting-started');

  return (
    <div className="integration-card app-frame" id="integracion">
      <TabList tabs={tabs} active={active} onChange={setActive} label={text('Formas de integrar KrabPdf', 'Ways to integrate KrabPdf')} prefix="integration" className="integration-tabs" />
      {tabs.map(({ id, label }) => (
        <div key={id} role="tabpanel" id={`integration-panel-${id}`} aria-labelledby={`integration-tab-${id}`} hidden={active !== id}>
          {active === id && <>
            <p className="integration-instructions">{example.instructions}</p>
            {id !== 'dotnet' && id !== 'rest' && (
              <p className="integration-instructions"><a className="integration-guide" href={sample}>{text('Ver el HTML de ejemplo', 'Get the sample HTML')}</a></p>
            )}
            {example.blocks.map(block => <ExampleBlock key={block.title} {...block} locale={locale} />)}
            <p className="integration-instructions">
              <a className="integration-guide" href={paths[id]}>{text(`Guía · ${label}`, `${label} guide`)}</a>
            </p>
          </>}
        </div>
      ))}
    </div>
  );
}
