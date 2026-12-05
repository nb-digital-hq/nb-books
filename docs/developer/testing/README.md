# Estrategia de Testing (Testing Strategy)

> **Estado:** Implementado. La tabla describe qué cubre cada capa y con qué herramienta.

La arquitectura de NB Books (Tauri) presenta desafíos únicos de testing, ya que combina un backend de sistemas (Rust), un puente de comunicación asíncrono (IPC) y un frontend reactivo renderizado por el motor nativo del SO (WebKitGTK, WebView2, WKWebView).

Nuestra estrategia se divide en capas que priorizan la estabilidad del Core.

---

## La Pirámide de NB Books

| # | Capa | Qué cubre | Cómo se cumple |
|---|---|---|---|
| 1 | Unit Tests (Rust) | Lógica pura de cada módulo | `cargo test` en `src-tauri`, con pruebas junto a cada módulo y en `src-tauri/tests/` |
| 2 | Unit/Component Tests (Svelte/TS) | Stores, capa de acceso al puente y sistema de diseño | Vitest; la accesibilidad de los componentes la hacen cumplir los avisos bloqueantes del compilador de Svelte y `scripts/check-ui.mjs` |
| 3 | Integration Tests | Comandos de Tauri sobre el estado compartido, sin abrir ventana | `src-tauri/tests/` |
| 4 | Contract Tests | Contrato IPC y esquema de eventos entre Rust y TypeScript | Tipos generados con `ts-rs`; deriva comprobada por `pnpm check:bindings` |
| 5 | End-to-End | La compilación de producción en un navegador real con el runtime simulado, y el binario con un directorio de datos aislado | Playwright (`e2e/`): flujo, accesibilidad, continuidad visual, identidad de la suite y rendimiento; humo del arranque real |
| 6 | Performance Tests | Presupuestos de rendimiento | `pnpm baseline` y `e2e/rendimiento.spec.ts` |
| 7 | Chaos Tests | Caídas de componentes, base bloqueada o corrupta, entrada hostil | Escenarios activos en `src-tauri/tests/caos.rs` |
| 8 | Accessibility Tests | WCAG sobre la carcasa y el lector | `e2e/accesibilidad.spec.ts` y la pasada manual con [lectores de pantalla](screen-readers.md) |

---

## Contenido de la Sección

* [**Unit Tests**](unit.md): Frameworks (Cargo Test, Vitest) y reglas de mocking.
* [**Integration Tests**](integration.md): Cómo testear la capa de comandos Tauri sin abrir ventanas reales.
* [**Contract Tests**](contract.md): Pruebas de esquema para el puente IPC y los eventos.
* [**End-to-End y Regresión**](regression.md): Flujos críticos (Smoke Tests) sobre el binario compilado.
* [**Performance Testing**](../../audit/performance/testing.md): Verificación de arranque, RAM y rendimiento de renderizado.
* [**Chaos Testing**](chaos.md): Degradación elegante sometida a prueba automatizada.
* [**Lectores de pantalla**](screen-readers.md): La lista que **no** se puede automatizar, y el registro de
  cada pasada. Ninguna herramienta sustituye a una persona con el lector encendido.

---

## Criterio de "hecho" (Definition of Done)

Ningún PR que introduzca lógica nueva se fusiona sin:

1. Pruebas unitarias de la lógica pura añadida.
2. Un test de contrato si el PR modifica un tipo que cruza el puente IPC.
3. Una prueba de regresión si el PR corrige un bug reportado (el test debe fallar antes del fix).

## Backend gráfico en Linux

El recorrido nativo se ejecuta con WebKitGTK. En una sesión Wayland donde la espera de fotogramas no avanza,
puede ejecutarse `GDK_BACKEND=x11 pnpm verify` si existe un servidor X11 disponible. Esto selecciona el backend
de GTK; no omite el recorrido ni cambia sus presupuestos. El resultado indica qué backend se probó.
