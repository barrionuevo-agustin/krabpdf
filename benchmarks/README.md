# Reproducir los benchmarks

La corrida de **0.1.0-alpha.2** en Linux incluye REST con 1, 4 y 8 clientes, un control anterior a la corrección del pie y el NuGet instalado en .NET 10. [Resultados y método de alpha.2](../docs/guides/rendimiento-alpha2.md) · [Datos por ensayo](results/alpha2)

## Windows x64

Ejecutá la suite desde la raíz del repositorio. Usá los binarios publicados de KrabPdf y las mismas versiones de los otros motores para comparar con la corrida publicada.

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

[Resultados y método de la corrida en Windows](../docs/guides/rendimiento.md)

## Linux x64

El workflow de GitHub Actions prepara Ubuntu 24.04, descarga los binarios publicados y ejecuta la comparación en serie y la prueba de carga en dos máquinas del mismo tipo. Descargá los artefactos `linux-benchmark-serial` y `linux-benchmark-load` desde la ejecución. [Workflow de benchmarks en Linux](https://github.com/barrionuevo-agustin/krabpdf/actions/workflows/benchmark-linux.yml)

```sh
gh workflow run benchmark-linux.yml --ref master
gh run download RUN_ID --pattern 'linux-benchmark-*'
```

Para repetir solo la prueba de carga con Python 3.10 o posterior, prepará las dependencias de Python, las fuentes Liberation y los binarios de Linux x64. Usá los documentos sintéticos de esta suite en un entorno aislado. La prueba desactiva el sandbox de Chrome en Linux, enlaza sus endpoints de prueba a la máquina local y reutiliza una pestaña por cliente.

```sh
python -m pip install -r benchmarks/requirements.txt
python benchmarks/load.py \
  --server /ruta/krabpdf-server \
  --chrome /ruta/chrome-headless-shell \
  --concurrency 1 2 4 8 --seconds 6 --trials 3 --warmups 3 \
  --work /ruta/bench-work --output /ruta/bench-load.json
```

El proceso se reinicia por ensayo. Cada cliente conserva su conexión REST o pestaña y emite una conversión por vez. La ventana cronometrada empieza después de los calentamientos y termina cuando concluyen las últimas conversiones iniciadas dentro de la ventana. El corredor comprueba la firma y el cierre de cada PDF, y verifica el contenido de cada salida distinta al finalizar. Los resultados incluyen errores, p50, p95, PDF válidos por segundo, RSS pico muestreado y el máximo de RSS (`VmHWM`) del proceso principal cuando Linux lo expone.

[Resultados y método de la corrida en Linux](../docs/guides/rendimiento-linux.md)

## Perfil y comparación pareada

El workflow de perfilado toma muestras de CPU de la release publicada durante la misma carga REST. El workflow de optimización compila el servidor del commit elegido, comprueba los PDF y alterna la release con el binario compilado en el mismo runner. También toma muestras del binario optimizado. [Perfilado en GitHub Actions](https://github.com/barrionuevo-agustin/krabpdf/actions/workflows/profile-linux.yml) · [Benchmark antes y después](https://github.com/barrionuevo-agustin/krabpdf/actions/workflows/benchmark-optimization.yml)

```sh
gh workflow run profile-linux.yml --ref master
gh workflow run benchmark-optimization.yml --ref master
gh run download RUN_ID --pattern 'linux-*'
```

Para repetir solo la comparación pareada con dos ejecutables en un equipo propio, usá `load.py` con `--baseline-server` y `--server`. El corredor alterna ambas variantes junto con los casos y niveles de concurrencia, verifica los PDF y registra cuántos milisegundos de CPU consumió el servidor por cada PDF válido.

```sh
python benchmarks/load.py \
  --baseline-server /ruta/release/krabpdf-server \
  --server /ruta/optimizado/krabpdf-server \
  --krab-version "$(git rev-parse HEAD)" \
  --work /ruta/bench-work --output /ruta/antes-y-despues.json
```

[Perfil y resultados publicados](../docs/guides/perfil-linux.md)

## Factura larga y comparación de cada cambio

Generá el caso sintético `invoice-long.html` junto a `invoice-long.options.json` con el proyecto de [pruebas locales de Mipyme](../tests/mipyme/README.md). Conservá las fuentes de impresión en Linux. El benchmark de referencia usó Arial para reproducir los cortes en diez páginas.

Compilá el control desde `65ecf14` con `cargo +1.101.0 build --release --locked -p krabpdf -p krabpdf-server`. En el commit de los prototipos, preservá la CLI y el servidor de cada build en un directorio diferente antes de compilar el siguiente.

| Variante | Argumentos adicionales de Cargo |
| --- | --- |
| Solo CSS base reutilizado | `--no-default-features --features krabpdf/cached-default-stylesheet` |
| Solo escritor compartido | `--no-default-features --features krabpdf/single-sheet-writer` |
| Ambas optimizaciones | Features por defecto |

Comprobá los PDF de cada variante contra el control antes de medir.

```sh
python3 benchmarks/compare_outputs.py \
  --before /ruta/control/krabpdf --after /ruta/ambos/krabpdf \
  --invoice /ruta/sinteticos/invoice-long.html \
  --work /ruta/verificacion --output /ruta/ambos-equivalencia.json

python3 benchmarks/load.py \
  --baseline-server /ruta/control/krabpdf-server --baseline-version 65ecf14 \
  --server /ruta/ambos/krabpdf-server --krab-version "$(git rev-parse HEAD)" \
  --variant stylesheet /ruta/css/krabpdf-server \
  --variant writer /ruta/escritor/krabpdf-server \
  --invoice /ruta/sinteticos/invoice-long.html --concurrency 1 4 8 \
  --seconds 4 --trials 3 --warmups 3 --work /ruta/carga --output /ruta/resultado.json
```

[Resultados de la factura en Linux](../docs/guides/factura-linux.md)

Para repetir solo la factura a un cliente con ventanas más largas, añadí `--cases invoice` y usá `--concurrency 1 --seconds 16 --trials 3`.
