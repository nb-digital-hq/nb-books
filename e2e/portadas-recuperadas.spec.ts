import { expect, test } from '@playwright/test';

import { montarPuente } from './puente';

test('la Biblioteca abierta pinta las portadas cuando se recuperan', async ({ page }) => {
  await montarPuente(page);
  // Con la caché vacía, el runtime devuelve la página sin portadas y las rehace por detrás.
  await page.addInitScript(() => {
    type Pagina = { items: { coverPath: string | null }[] };
    const global = window as unknown as {
      __TAURI_INTERNALS__: { invoke: (comando: string, args?: unknown) => Promise<unknown> };
      __recuperadas?: boolean;
    };
    const runtime = global.__TAURI_INTERNALS__;
    const invocar = runtime.invoke;
    runtime.invoke = async (comando, args) => {
      const respuesta = await invocar(comando, args);
      if (comando !== 'browse_library' || global.__recuperadas) return respuesta;
      const pagina = respuesta as Pagina;
      return { ...pagina, items: pagina.items.map((i) => ({ ...i, coverPath: null })) };
    };
  });
  await page.goto('/');
  await page
    .locator('.nb-lateral')
    .getByRole('button', { name: 'Biblioteca', exact: true })
    .click();
  const tarjetas = page.locator('.nb-rejilla .nb-tarjeta');
  await expect(tarjetas.first()).toBeVisible();
  await expect(tarjetas.locator('[data-generada="true"]').first()).toBeVisible();
  await expect(tarjetas.locator('img')).toHaveCount(0);

  await page.evaluate(() => {
    const global = window as unknown as {
      __recuperadas: boolean;
      __nbEmitir: (evento: string, carga: unknown) => void;
    };
    global.__recuperadas = true;
    global.__nbEmitir('CoversRecovered', { type: 'CoversRecovered', count: 3 });
  });
  await expect(tarjetas.locator('img').first()).toBeAttached();
});
