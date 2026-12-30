import { expect, type Page, test } from '@playwright/test';

import { argumentosDe, montarPuente } from './puente';

/** El teléfono va por el capítulo 3, al 62,9 %. */
async function conElTelefonoAdelante(page: Page) {
  await montarPuente(page, { capitulos: 3 });
  await page.addInitScript(() => {
    const runtime = (
      window as unknown as {
        __TAURI_INTERNALS__: { invoke: (comando: string, args?: unknown) => Promise<unknown> };
      }
    ).__TAURI_INTERNALS__;
    const invocar = runtime.invoke;
    let locator: Record<string, unknown> = {};
    runtime.invoke = async (comando, args) => {
      const respuesta = await invocar(comando, args);
      if (comando === 'open_document') {
        locator = (respuesta as { locator: Record<string, unknown> }).locator;
      }
      if (comando !== 'mobile_position') return respuesta;
      return {
        nombre: 'Mi teléfono',
        progresion: 0.629,
        locator: { ...locator, href: 'c3.xhtml' }
      };
    };
  });
  await page.goto('/');
  await page.getByRole('button', { name: 'Continuar' }).click();
  await expect(page.locator('.nb-superficie')).toBeVisible();
}

const capitulosPintados = async (page: Page) =>
  ((await argumentosDe(page, 'render_document')) as Array<{ locator?: { href?: string } }>).map(
    (a) => a.locator?.href
  );

test('al abrir un libro se ofrece ir a donde va el teléfono, y se va al aceptar', async ({
  page
}) => {
  await conElTelefonoAdelante(page);
  await expect(page.getByText('Mi teléfono va más adelante en este libro: 62 %.')).toBeVisible();
  // Es un ofrecimiento: sin aceptarlo no se mueve nada.
  expect(await capitulosPintados(page)).not.toContain('c3.xhtml');

  const ir = page.getByRole('button', { name: 'Ir ahí' });
  await ir.focus();
  await page.keyboard.press('Enter');
  await expect.poll(() => capitulosPintados(page)).toContain('c3.xhtml');
  await expect(ir).toHaveCount(0);
});

test('sin ningún teléfono más adelante no se dice nada', async ({ page }) => {
  await montarPuente(page, { capitulos: 3 });
  await page.goto('/');
  await page.getByRole('button', { name: 'Continuar' }).click();
  await expect(page.locator('.nb-superficie')).toBeVisible();
  await expect.poll(async () => (await argumentosDe(page, 'mobile_position')).length).toBe(1);
  await expect(page.getByRole('button', { name: 'Ir ahí' })).toHaveCount(0);
});
