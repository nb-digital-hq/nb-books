import { expect, type Locator, test } from '@playwright/test';

import { montarPuente } from './puente';

/** Lo que se sale de la barra o se monta sobre otra cosa. */
const encimadas = (barra: Locator) =>
  barra.evaluate((b) => {
    const cajas = [
      ...b.querySelectorAll(
        'button, .nb-barra-capitulo, .nb-barra-detalle, .nb-barra-porcentaje, .nb-barra-carril'
      )
    ]
      .map((e) => ({
        quien: e.getAttribute('aria-label') ?? e.className,
        r: e.getBoundingClientRect()
      }))
      .filter(({ r }) => r.width > 0);
    const b0 = b.getBoundingClientRect();
    const mal: string[] = cajas
      .filter(({ r }) => r.left < b0.left - 1 || r.right > b0.right + 1)
      .map(({ quien }) => `fuera: ${quien}`);
    for (const [i, x] of cajas.entries())
      for (const y of cajas.slice(i + 1))
        if (
          x.r.right > y.r.left + 1 &&
          x.r.left < y.r.right - 1 &&
          x.r.bottom > y.r.top + 1 &&
          x.r.top < y.r.bottom - 1
        )
          mal.push(`${x.quien} con ${y.quien}`);
    return mal;
  });

/** La barra de abajo, del ancho mínimo de la ventana al grande: nada encima de nada. */
for (const ancho of [640, 760, 900, 1100, 1224, 1440, 1920])
  test(`la barra del libro abierto cabe entera a ${ancho}`, async ({ page }) => {
    await page.setViewportSize({ width: ancho, height: 760 });
    await montarPuente(page);
    await page.goto('/');
    await page.getByRole('button', { name: 'Continuar' }).click();
    const barra = page.locator('.nb-barra-lectura');
    await expect(barra).toBeVisible();
    for (const seccion of ['lector', 'inicio']) {
      if (seccion === 'inicio')
        await page.getByRole('button', { name: 'Inicio', exact: true }).first().click();
      await expect(barra).toBeVisible();
      if (process.env.NB_VISTA)
        await barra.screenshot({ path: `${process.env.NB_VISTA}/barra-${ancho}-${seccion}.png` });
      const encima = await encimadas(barra);
      expect(encima, seccion).toEqual([]);
    }
  });

for (const ancho of [640, 780, 900, 1224, 1920])
  test(`la barra del audiolibro cabe entera a ${ancho}`, async ({ page }) => {
    await page.setViewportSize({ width: ancho, height: 760 });
    await page.addInitScript(() => {
      (globalThis as Record<string, unknown>).__nbAudiolibro = true;
    });
    await montarPuente(page);
    await page.goto('/');
    await page.getByRole('button', { name: 'Audiolibros', exact: true }).first().click();
    await page
      .getByRole('button', { name: /Cien Años de Soledad/ })
      .first()
      .click();
    const barra = page.locator('.nb-barra-audio');
    await expect(barra).toBeVisible();
    if (process.env.NB_VISTA)
      await barra.screenshot({ path: `${process.env.NB_VISTA}/audio-${ancho}.png` });
    expect(await encimadas(barra)).toEqual([]);
    if (ancho >= 1224) {
      const corta = await barra
        .locator('.nb-titulo')
        .evaluate((e) => e.scrollWidth > e.clientWidth);
      expect(corta, 'el título se corta teniendo sitio').toBe(false);
    }
  });

for (const alto of [480, 760])
  test(`en la ventana mínima, de ${alto} de alto, Ajustes enseña todas sus secciones`, async ({
    page
  }) => {
    await page.setViewportSize({ width: 640, height: alto });
    await montarPuente(page);
    await page.goto('/');
    await page.getByRole('button', { name: 'Ajustes', exact: true }).first().click();
    const secciones = page.locator('.nb-ajustes-destino');
    await expect(secciones).toHaveCount(12);
    for (const s of await secciones.all()) await expect(s).toBeInViewport({ ratio: 0.98 });
    if (process.env.NB_VISTA)
      await page.screenshot({ path: `${process.env.NB_VISTA}/ajustes-${alto}.png` });
    // Y queda sitio para la sección abierta.
    const contenido = await page.locator('.nb-ajustes-contenido').boundingBox();
    expect(contenido?.height).toBeGreaterThan(160);
    await secciones.filter({ hasText: 'Acerca de' }).click();
    await expect(secciones.filter({ hasText: 'Acerca de' })).toHaveAttribute(
      'aria-current',
      'true'
    );
  });
