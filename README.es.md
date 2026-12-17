# ARA 1295 — Gestor de Pequeñas Tiendas

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![Demo de ARA 1295](assets/demo.gif)

![Logo de ARA 1295](assets/logo.svg)

**Tu escaparate, con los indicadores que importan.** ARA 1295 organiza los
procesos de una pequeña tienda — caja, escaparate, almacén, entregas,
atención al cliente — y convierte margen, conversión, satisfacción, tareas
y stock en una nota de salud (0–100) por proceso, señalando el cuello de
botella y las próximas acciones. Local y privado: funciona solo en tu
máquina, sin nube, sin telemetría y sin dependencias externas (solo la
biblioteca estándar de Rust).

## Qué hace

Para cada proceso aportas ingresos, costo, conversión %, días de stock,
satisfacción (0–10) y tareas hechas/total. ARA 1295 calcula:

- **Margen** — `(ingresos − costo) / ingresos`, absoluto y porcentual;
- **Salud 0–100** — mezcla ponderada: margen 30%, satisfacción 25%,
  conversión 20%, tareas 15%, stock 10% (el stock es más sano entre 3 y 30
  días; demasiado poco arriesga faltantes, demasiado atrapa caja en la
  estantería);
- **Estado** — prosperando (≥75), estable (≥55), atención (≥40), crítico (<40);
- **Cuello de botella** — el componente más débil, con tres próximas
  acciones concretas;
- **Totales de la tienda** — ingresos, costo, margen general, salud media y
  cuántos procesos necesitan atención.

La página web es un escaparate esmeralda: toldo a rayas, paneles de
indicadores en la ventana y etiquetas amarillas de precio en la estantería
— toca una etiqueta para inspeccionar el proceso. La interfaz es totalmente
trilingüe (EN por defecto, PT, ES), con selector visible y preferencia
guardada en `localStorage`.

## Demo (salida real, datos ficticios fijos, 2026-12-17)

```text
$ ./bin/ara1295 demo
ARA 1295 — Small Shop Manager (demo, 2026-12-17)
- Checkout         health  81.5 thriving  margin  34.2% conv   32% sat 8.6 tasks 18/20 stock 12d -> margin: review_prices, cut_waste, renegotiate
- Customer care    health  80.7 thriving  margin  33.3% conv   27% sat 9.2 tasks 19/20 stock  5d -> margin: review_prices, cut_waste, renegotiate
- Delivery         health  75.5 thriving  margin  33.3% conv   24% sat 8.1 tasks 15/17 stock  9d -> conversion: improve_display, train_pitch, follow_up
- Window display   health  70.0 stable    margin  33.7% conv   18% sat 7.8 tasks 12/16 stock 21d -> conversion: improve_display, train_pitch, follow_up
- Stockroom        health  36.3 critical  margin   7.8% conv    9% sat 6.4 tasks 9/18 stock 68d -> margin: review_prices, cut_waste, renegotiate
5 processes · revenue $47200 · cost $32900 · overall margin 30.3% · mean health 68.8 · 1 need attention · best Checkout · worst Stockroom
```

![Captura de ARA 1295](assets/print.png)

![Gráfico de salud de los procesos](assets/grafico.svg)

## Cómo ejecutarlo

Requiere Rust (`cargo`). Ninguna crate externa.

```sh
make demo        # demo determinística
make serve       # interfaz web en http://127.0.0.1:12950
./bin/ara1295 analyze exemplo/loja.json   # analiza tu propio JSON
./bin/ara1295 grafico assets/grafico.svg  # regenera el gráfico
./bin/ara1295 --version
./bin/ara1295 demo --lang es              # título de la CLI en ES (también pt)
```

Formato de entrada (`exemplo/loja.json`):

```json
{"processes": [{"process": "Checkout", "revenue": 18400, "cost": 12100,
  "conversion": 32, "stock_days": 12, "satisfaction": 8.6,
  "tasks_done": 18, "tasks_total": 20}]}
```

## API (solo local, 127.0.0.1:12950)

- `GET /api/health` → `{"ok":true,"agente":"ara1295","porta":12950}`
- `GET /api/demo` → análisis de la demo en JSON
- `POST /api/analyze` → cuerpo como el JSON de ejemplo, devuelve el análisis

## Pruebas

```sh
make check   # cargo test + diff del gráfico + demo + analyze en el ejemplo
```

8 pruebas de integración cubren el ranking y los totales de la demo, los
límites de salud/estado, la detección del cuello de botella, errores de
validación, lectura de JSON, determinismo del gráfico, la página trilingüe
(mismo conjunto de claves i18n en EN/PT/ES, selector, `localStorage`) y los
tres README enlazados.

## Privacidad

Todo funciona localmente en `127.0.0.1:12950`. Sin red externa, sin CDN, sin
telemetría, sin cuentas. Los números de tu tienda nunca salen de tu máquina.

## Límites honestos

ARA 1295 es un organizador local a partir de números que aportas; los pesos
de la salud son una heurística simple y transparente, no una auditoría. No
sustituye a un contador ni a un asesor de negocios: revisa las normas
fiscales, laborales y de licencias con un profesional cualificado.

## Licencia

MIT — Copyright (c) 2026 allyxzs. Ver [LICENSE](LICENSE).
