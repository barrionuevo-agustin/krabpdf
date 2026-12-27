# Pruebas de compatibilidad con Mipyme

Las pruebas usan un checkout local autorizado de print-center y sus DLL de desarrollo. El proyecto de pruebas compila las plantillas Razor desde ese checkout. Las plantillas, los HTML generados y los PDF de operaciones reales están fuera de los fixtures publicados en este repositorio.

Con el SDK de .NET 10, proporcioná rutas absolutas al checkout, al directorio de resultados y, si querés generar los PDF de referencia, a un ejecutable de Chromium. Para repetir la configuración usada actualmente por Mipyme, usá Chrome Headless Shell 135.0.7049.42 como referencia.

```powershell
dotnet run --project tests/mipyme/MipymeFixtures.csproj `
  -p:MipymePrintCenter=C:/ruta/print-center -- `
  C:/ruta/fixtures C:/ruta/chrome-headless-shell.exe
```

El proyecto busca las DLL en `bin/Debug/net10.0` dentro de print-center. Para un build distinto, podés indicar `-p:MipymeBinaryPath=C:/ruta/al/build` antes de `--`.

Renderizá cada HTML con el archivo `.options.json` que lo acompaña y guardá el resultado en el mismo directorio con el sufijo `.krabpdf.pdf`. Las opciones de factura exigen `#ready-for-print`. Las de los documentos clínicos desactivan JavaScript y configuran el pie repetido con referencia y numeración.

```powershell
cargo run --locked -- render C:/ruta/fixtures/invoice-long.html C:/ruta/fixtures/invoice-long.krabpdf.pdf C:/ruta/fixtures/invoice-long.options.json
python -m pip install pymupdf pillow zxing-cpp
python tests/mipyme/compare.py C:/ruta/fixtures
```

La comparación verifica medidas de página, la posición de la marca de calibración, los ítems de cada página, las etiquetas de copia, los totales y el contenido del QR. También mide la separación entre el borde de la última fila de la factura y la línea superior del pie. Los casos estáticos comprueban marcadores de contenido por página, el pie clínico repetido y la presencia, posición y tamaño de los logos sintéticos. Pasá `--case invoice-long` para comprobar solo la factura larga.
