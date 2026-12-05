import { mkdir, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { expect, test } from '@playwright/test';
import { montarPuente } from './puente';

test('la carcasa comparte las medidas de Sound y conserva el riel y sus controles', async ({
  page
}) => {
  await montarPuente(page);
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto('/');
  await expect(page.getByRole('heading', { name: 'Cien Años de Soledad' })).toBeVisible();
  const medidas = async () =>
    page.evaluate(() => {
      const caja = (selector: string) => {
        const el = document.querySelector(selector);
        if (!el) throw new Error(selector);
        const { x, y, width, height } = el.getBoundingClientRect();
        return { x, y, width, height };
      };
      return {
        lateral: caja('.nb-lateral'),
        superior: caja('.nb-banner'),
        buscador: caja('.nb-buscador-entrada'),
        lienzo: caja('.nb-cuerpo'),
        logo: caja('.nb-logo'),
        cuerpo: getComputedStyle(document.body).fontSize,
        desborde: document.documentElement.scrollWidth > innerWidth
      };
    });
  const inicial = await medidas();
  expect(inicial.lateral.width).toBe(240);
  expect(inicial.superior.height).toBe(64);
  expect(inicial.buscador.height).toBe(44);
  expect(inicial.lienzo.x).toBe(240);
  expect(inicial.lienzo.y).toBe(64);
  expect(inicial.logo.width).toBe(72);
  expect(inicial.cuerpo).toBe('15px');
  expect(inicial.desborde).toBe(false);
  // Referencia medida con Sound a 1280 × 800, Inter y escala 100 %.
  for (const [selector, esperado] of [
    ['.nb-logo', { x: 79, y: 16, width: 72, height: 72 }],
    ['.nb-nav-rotulo', { x: 12, y: 112, width: 206, height: 14.390625 }],
    ['.nb-destino', { x: 12, y: 134.390625, width: 206, height: 44 }],
    ['.nb-lateral-pie-colapso', { x: 0, y: 712, width: 230, height: 88 }]
  ] as const) {
    const caja = await page.locator(selector).first().boundingBox();
    expect(caja, selector).not.toBeNull();
    for (const propiedad of ['x', 'y', 'width', 'height'] as const) {
      expect(caja?.[propiedad], `${selector}: ${propiedad}`).toBeCloseTo(esperado[propiedad], 1);
    }
  }

  await page.setViewportSize({ width: 1920, height: 1080 });
  await expect
    .poll(async () =>
      page.locator('.nb-buscador').evaluate((el) => el.getBoundingClientRect().width)
    )
    .toBe(640);
  const extremo = await page
    .locator('.nb-acciones-barra')
    .evaluate((el) => el.getBoundingClientRect().right);
  expect(extremo).toBe(1920 - 24);
  await page.setViewportSize({ width: 1280, height: 800 });
  const marca = page.locator('.nb-logo');
  await expect(marca).toHaveAttribute('src', /NB_Books\.svg$/);
  await expect(marca).toHaveAttribute('draggable', 'false');
  const origen = await marca.getAttribute('src');
  await page.getByRole('button', { name: 'Ajustes', exact: true }).click();
  await page.locator('[data-tema="sound_terciopelo_borgona"]').click();
  await expect(marca).toHaveAttribute('src', origen ?? '');
  // Cada columna de Ajustes se desplaza por su cuenta: se vuelven las dos arriba.
  await page.locator('main').evaluate((el) => {
    el.scrollTop = 0;
  });
  await page.locator('.nb-ajustes-contenido').evaluate((el) => {
    el.scrollTop = 0;
  });
  for (const [selector, x, y, width] of [
    ['.nb-ajustes-nav', 264, 72, 224],
    ['.nb-ajustes-contenido > .nb-seccion', 520, 72, 710],
    ['.nb-lenguajes', 544, 229.59375, 662],
    ['.nb-maqueta-tarjeta', 544, 449.59375, 159.5]
  ] as const) {
    const caja = await page.locator(selector).first().boundingBox();
    expect(caja?.x, selector).toBeCloseTo(x, 1);
    expect(caja?.y, selector).toBeCloseTo(y, 1);
    expect(caja?.width, selector).toBeCloseTo(width, 1);
  }

  for (const selector of ['.nb-lenguaje-opcion', '.nb-maqueta-tarjeta', '.nb-tipografia-opcion']) {
    expect(
      await page
        .locator(selector)
        .first()
        .evaluate((el) => getComputedStyle(el).borderRadius)
    ).toBe('16px');
  }
  await page.getByRole('button', { name: 'Inicio', exact: true }).click();
  await page.setViewportSize({ width: 900, height: 800 });
  await expect.poll(async () => (await medidas()).logo.width).toBe(44);
  await expect(page.getByRole('button', { name: 'Biblioteca', exact: true })).toHaveAttribute(
    'data-plegado',
    'true'
  );
  await page.setViewportSize({ width: 1280, height: 800 });
  await expect.poll(async () => (await medidas()).lateral.width).toBe(240);
  const plegar = page.getByRole('button', { name: 'Contraer', exact: true });
  await plegar.focus();
  await page.keyboard.press('Enter');
  await expect.poll(async () => (await medidas()).lateral.width).toBe(80);
  for (const width of [560, 720, 900]) {
    await page.setViewportSize({ width, height: 800 });
    await expect.poll(async () => (await medidas()).lateral.width).toBe(80);
    await expect.poll(async () => (await medidas()).lienzo.x).toBe(80);
    const actual = await medidas();
    expect(actual.lateral.x).toBe(0);
    expect(actual.lienzo.x).toBe(80);
    expect(actual.desborde).toBe(false);
    await expect(
      page.getByRole('button', { name: 'Pantalla completa', exact: true })
    ).toBeVisible();
    await expect(page.getByRole('button', { name: 'Biblioteca', exact: true })).toBeVisible();
  }
});

test('capturas de identidad en temas oscuro y claro para contraste con Sound', async ({ page }) => {
  test.skip(!process.env.NB_UI_QA, 'Artefactos de revisión visual solicitada.');
  await montarPuente(page);
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto('/');
  await expect(page.getByRole('heading', { name: 'Cien Años de Soledad' })).toBeVisible();
  const carpeta = `${homedir()}/.cache/nb-books-paridad-20261201/books`;
  await mkdir(carpeta, { recursive: true });
  for (const tema of ['sound_terciopelo_borgona', 'books_marfil_dorado']) {
    await page.getByRole('button', { name: 'Ajustes', exact: true }).click();
    await page.locator(`[data-tema="${tema}"]`).click();
    await expect(page.locator('html')).toHaveAttribute('data-theme', tema);
    for (const vista of ['Ajustes', 'Inicio', 'Biblioteca', 'Estudio']) {
      await page.locator('.nb-lateral').getByRole('button', { name: vista, exact: true }).click();
      await page.evaluate(async () => {
        await document.fonts.ready;
        const main = document.querySelector('main');
        if (main) main.scrollTop = 0;
      });
      await page.screenshot({ path: `${carpeta}/${tema}-${vista}.png` });
      if (vista === 'Ajustes' && tema === 'sound_terciopelo_borgona') {
        const medidas = await page.evaluate(() =>
          Object.fromEntries(
            Object.entries({
              lateral: '.nb-lateral',
              logo: '.nb-logo',
              rotulo: '.nb-nav-rotulo',
              destino: '.nb-destino',
              superior: '.nb-banner',
              busqueda: '.nb-buscador-entrada',
              acciones: '.nb-acciones-barra',
              marco: '.nb-ajustes',
              indice: '.nb-ajustes-nav',
              contenido: '.nb-ajustes-contenido',
              titulo: '.nb-ajustes-titulo',
              seccion: '.nb-ajustes-contenido > .nb-seccion',
              tituloSeccion: '.nb-seccion-titulo',
              idioma: '.nb-ajustes .nb-fila',
              lenguajes: '.nb-lenguajes',
              lenguaje: '.nb-lenguaje-opcion',
              grupo: '.nb-apariencia-h3',
              tema: '.nb-maqueta-tarjeta',
              maqueta: '.nb-maqueta-tema'
            }).map(([clave, selector]) => {
              const el = document.querySelector(selector);
              if (!el) return [clave, null];
              const r = el.getBoundingClientRect(),
                s = getComputedStyle(el);
              return [
                clave,
                {
                  x: r.x,
                  y: r.y,
                  w: r.width,
                  h: r.height,
                  font: s.fontFamily,
                  tamano: s.fontSize,
                  peso: s.fontWeight,
                  padding: s.padding,
                  gap: s.gap,
                  borde: s.borderRadius
                }
              ];
            })
          )
        );
        await writeFile(`${carpeta}/medidas.json`, JSON.stringify(medidas, null, 2));
      }
    }
  }
});

test('el tamaño de interfaz amplía texto, marca y controles en la misma proporción que Sound', async ({
  page
}) => {
  await montarPuente(page);
  await page.setViewportSize({ width: 1920, height: 1080 });
  await page.goto('/');
  await page.getByRole('button', { name: 'Ajustes', exact: true }).click();
  await page.getByRole('radio', { name: '125 %', exact: true }).click();
  await expect
    .poll(() => page.locator('.nb-banner').evaluate((el) => el.getBoundingClientRect().height))
    .toBe(80);
  expect(await page.locator('.nb-logo').evaluate((el) => el.getBoundingClientRect().width)).toBe(
    90
  );
  expect(await page.evaluate(() => getComputedStyle(document.body).fontSize)).toBe('18.75px');
  await page.getByRole('radio', { name: '100 %', exact: true }).click();
  await expect
    .poll(() => page.locator('.nb-banner').evaluate((el) => el.getBoundingClientRect().height))
    .toBe(64);
});

test('una escala anterior del 200 por ciento sigue siendo legible sin salir de la ventana', async ({
  page
}) => {
  await montarPuente(page);
  await page.addInitScript(() => {
    const runtime = (
      window as unknown as {
        __TAURI_INTERNALS__: { invoke: (comando: string, args?: unknown) => Promise<unknown> };
      }
    ).__TAURI_INTERNALS__;
    const invocar = runtime.invoke;
    runtime.invoke = async (comando, args) => {
      const respuesta = await invocar(comando, args);
      if (comando !== 'settings_snapshot') return respuesta;
      return (respuesta as Array<{ key: string; value: unknown }>).map((ajuste) =>
        ajuste.key === 'font_scale' ? { ...ajuste, value: 2 } : ajuste
      );
    };
  });
  await page.setViewportSize({ width: 1920, height: 1080 });
  await page.goto('/');
  await expect
    .poll(() => page.evaluate(() => getComputedStyle(document.body).fontSize))
    .toBe('30px');
  for (const nombre of ['Añadir libros', 'Preparar audiolibros']) {
    await page.locator('.nb-banner').getByRole('button', { name: nombre, exact: true }).click();
    const caja = await page
      .getByRole('complementary', {
        name: nombre === 'Añadir libros' ? 'Añadir libros' : 'Audiolibros',
        exact: true
      })
      .boundingBox();
    expect(caja).not.toBeNull();
    expect(caja?.x).toBeGreaterThanOrEqual(0);
    expect((caja?.x ?? 0) + (caja?.width ?? 0)).toBeLessThanOrEqual(1920);
    await page.keyboard.press('Escape');
  }
});
