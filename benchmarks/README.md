# Reproducir los benchmarks

Ejecutá la suite desde la raíz del repositorio en Windows x64. Usá los binarios publicados de KrabPdf y las mismas versiones de los otros motores para comparar con la corrida publicada.

| Motor | Versión de la corrida publicada |
| --- | --- |
| [KrabPdf](https://github.com/barrionuevo-agustin/krabpdf/releases/tag/v0.1.0-alpha.1) | 0.1.0-alpha.1. Descargá el ZIP de Windows y el NuGet. |
| [Chrome for Testing](https://googlechromelabs.github.io/chrome-for-testing/known-good-versions-with-downloads.json) | Headless Shell 159.0.8154.112 y 135.0.7049.42 (la versión de referencia de Mipyme). |
| [WeasyPrint](https://github.com/Kozea/WeasyPrint/releases/tag/v70.0) | 70.0, paquete `weasyprint-windows-onedir.zip`. |
| [wkhtmltopdf](https://github.com/wkhtmltopdf/packaging/releases/tag/0.12.6-1) | 0.12.6 con Qt parcheado, archivo Windows x64. |

Con Python 3.9 o posterior y el SDK de .NET 10, instalá las dependencias y compilá el proceso de prueba desde un directorio que contenga el `.nupkg` de la release.

```powershell
python -m pip install -r benchmarks/requirements.txt
dotnet restore benchmarks/dotnet/RenderWorker.csproj --source C:/ruta/al/nuget
dotnet build benchmarks/dotnet/RenderWorker.csproj --no-restore -c Release
```

```powershell
python benchmarks/run.py `
  --krabpdf C:/ruta/al/krabpdf.exe `
  --server C:/ruta/al/krabpdf-server.exe `
  --chrome-current C:/ruta/chrome-159/chrome-headless-shell.exe `
  --chrome-mipyme C:/ruta/chrome-135/chrome-headless-shell.exe `
  --weasyprint C:/ruta/weasyprint.exe `
  --wkhtmltopdf C:/ruta/wkhtmltopdf.exe `
  --dotnet-worker benchmarks/dotnet/bin/Release/net10.0/RenderWorker.dll `
  --work C:/ruta/bench-work --output C:/ruta/bench-results.json
```

Los valores predeterminados son tres calentamientos por combinación, 25 muestras por caso y motor con proceso nuevo y 40 muestras por caso y motor con proceso persistente. El remito y el informe son los archivos públicos de la web. El libro se genera en el directorio de trabajo con ocho lotes de 35 filas. El JSON registra los SHA-256 de las entradas y los ejecutables comparados, el equipo, cada muestra y las verificaciones de contenido.

La suite requiere fuentes del sistema. Para comparar equipos, registrá las fuentes disponibles, el sistema operativo y el tipo de hardware. Ejecutá los motores en el mismo equipo, con los demás trabajos pesados detenidos. El corredor usa un orden pseudoaleatorio reproducible y procesa una conversión por vez.

[Resultados y método de la corrida publicada](../docs/guides/rendimiento.md)
