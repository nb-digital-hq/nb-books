import { expect, test } from '@playwright/test';
import { argumentosDe, montarPuente } from './puente';

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 850 });
  await montarPuente(page);
});

test('seleccionar texto conserva la vista y la barra lateral recupera su estado al salir', async ({
  page
}) => {
  await page.goto('/');
  const carcasa = page.locator('.nb-carcasa');
  await expect(carcasa).toHaveAttribute('data-plegada', 'false');
  await page.getByRole('button', { name: 'Continuar', exact: true }).click();
  const texto = page.getByText('Macondo era entonces', { exact: false }).first();
  await expect(texto).toBeVisible();
  await expect(carcasa).toHaveAttribute('data-plegada', 'true');
  await texto.dblclick();
  await expect
    .poll(() => page.evaluate(() => window.getSelection()?.toString().trim()))
    .not.toBe('');
  await expect(page.locator('.nb-lateral')).toBeVisible();
  await page
    .locator('.nb-lateral')
    .getByRole('button', { name: 'Biblioteca', exact: true })
    .click();
  await expect(carcasa).toHaveAttribute('data-plegada', 'false');
  await page.getByRole('button', { name: 'Contraer' }).click();
  await expect(carcasa).toHaveAttribute('data-plegada', 'true');
  await page.getByRole('button', { name: 'Continuar lectura', exact: true }).click();
  await expect(texto).toBeVisible();
  await expect(carcasa).toHaveAttribute('data-plegada', 'true');
  await page.getByRole('button', { name: 'Expandir barra lateral' }).click();
  await expect(carcasa).toHaveAttribute('data-plegada', 'false');
  await page
    .locator('.nb-lateral')
    .getByRole('button', { name: 'Biblioteca', exact: true })
    .click();
  await expect(carcasa).toHaveAttribute('data-plegada', 'true');
});

test('el lector amplía la columna al elegir ancho completo y conserva la selección al volver', async ({
  page
}) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Continuar', exact: true }).click();
  const texto = page.locator('.nb-texto').first();
  await expect(texto).toBeVisible();
  const ancho = () => texto.evaluate((el) => el.getBoundingClientRect().width);
  const centrado = await ancho();
  await page.getByRole('button', { name: /Ajustes del libro/i }).click();
  const selector = page.getByRole('button', { name: 'Distribución de lectura' });
  await selector.click();
  await page.getByRole('option', { name: 'Ancho completo' }).click();
  await page.getByRole('button', { name: 'Cerrar panel' }).click();
  await expect.poll(ancho).toBeGreaterThan(centrado);
  await expect
    .poll(() => argumentosDe(page, 'update_setting'))
    .toEqual(
      expect.arrayContaining([expect.objectContaining({ key: 'book_full_width', value: true })])
    );
  await page.getByRole('button', { name: /Ajustes del libro/i }).click();
  await expect(selector).toContainText('Ancho completo');
  await selector.click();
  await page.getByRole('option', { name: 'Página centrada' }).click();
  await page.getByRole('button', { name: 'Cerrar panel' }).click();
  await expect.poll(ancho).toBeCloseTo(centrado, 0);
});

test('el perfil conserva el nombre y permite sustituir y quitar la foto', async ({ page }) => {
  await page.goto('/');
  const perfil = page.getByRole('button', { name: 'Tu lectura', exact: true });
  await perfil.click();
  await expect(page.getByRole('heading', { name: 'Tu actividad' })).toBeVisible();
  await page.getByRole('button', { name: 'Cambiar nombre' }).click();
  const nombre = page.getByRole('textbox', { name: 'Tu nombre' });
  await nombre.fill('Lector de prueba');
  await nombre.press('Enter');
  await expect(page.getByRole('button', { name: 'Cambiar nombre' })).toBeFocused();
  await expect(page.getByRole('heading', { name: 'Lector de prueba' })).toBeVisible();
  const foto = page.getByRole('button', { name: 'Cambiar foto de perfil' });
  await foto.click();
  await expect(foto.locator('img')).toBeVisible();
  await page.locator('.nb-lateral').getByRole('button', { name: 'Inicio', exact: true }).click();
  await perfil.click();
  await expect(page.getByRole('heading', { name: 'Lector de prueba' })).toBeVisible();
  await expect(foto.locator('img')).toBeVisible();
  await page.getByRole('button', { name: 'Quitar foto' }).click();
  await expect(foto.locator('img')).toHaveCount(0);

  await page.setViewportSize({ width: 640, height: 480 });
  const region = page.getByRole('region', { name: 'Perfil', exact: true });
  await expect(region).toBeVisible();
  await expect
    .poll(() => region.evaluate((el) => el.scrollWidth - el.clientWidth))
    .toBeLessThanOrEqual(1);
});

test('acerca de incluye las actualizaciones y separa licencias y diagnóstico', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Ajustes', exact: true }).click();
  const indice = page.locator('.nb-ajustes-nav');
  const abrir = (name: string) => indice.getByRole('button', { name, exact: true }).click();
  await abrir('Acerca de');
  await expect(page.getByRole('button', { name: 'Preparar un diagnóstico' })).toHaveCount(0);
  // Actualizaciones vive dentro de Acerca de, como en NB Sound: ya no hay entrada suelta.
  await expect(page.getByRole('heading', { name: 'Actualizaciones' })).toBeVisible();
  await expect(indice.getByRole('button', { name: 'Actualizaciones', exact: true })).toHaveCount(0);
  const fuentes = page.getByRole('button', { name: 'Licencias de fuentes' });
  await fuentes.click();
  const licencia = page.getByRole('dialog', { name: 'Licencias de fuentes' });
  await expect(licencia).toBeVisible();
  await expect(licencia).toContainText('SIL OPEN FONT LICENSE Version 1.1');
  await expect(licencia).not.toContainText('# Tipografías incluidas');
  await page.keyboard.press('Escape');
  await expect(fuentes).toBeFocused();
  await abrir('Diagnóstico');
  await expect(page.getByRole('button', { name: 'Preparar un diagnóstico' })).toBeVisible();
  await abrir('Permisos');
  await expect(page.getByText('Destinos autorizados', { exact: true })).toHaveCount(0);
  await abrir('Privacidad y servicios en línea');
  await expect(page.getByText('Qué ha salido', { exact: true })).toHaveCount(0);
});

test('fluent conserva el fondo de la carcasa detrás de la búsqueda y las acciones', async ({
  page
}) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Ajustes', exact: true }).click();
  await page.getByRole('radio', { name: /^Fluent/i }).click();
  const banner = page.locator('.nb-banner');
  await expect(banner.getByRole('searchbox')).toBeVisible();
  await expect(banner.getByRole('button', { name: 'Dispositivos' })).toBeVisible();
  await expect(banner).toHaveCSS('background-color', 'rgba(0, 0, 0, 0)');
});

test('revocar una función retira todas sus autorizaciones sin mostrar la lista de destinos', async ({
  page
}) => {
  await page.goto('/');
  await page.evaluate(() => {
    const runtime = (
      window as unknown as {
        __TAURI_INTERNALS__: {
          invoke: (comando: string, args?: Record<string, unknown>) => Promise<unknown>;
        };
      }
    ).__TAURI_INTERNALS__;
    const invocar = runtime.invoke;
    let permisos = ['primero.invalid', 'segundo.invalid'];
    runtime.invoke = async (comando, args) => {
      const resultado = await invocar(comando, args);
      if (comando === 'revoke_network_consent') {
        permisos = permisos.filter((host) => host !== args?.host);
      }
      if (comando === 'network_report') {
        return {
          offline: true,
          consents: permisos.map((host) => ({ host, purpose: 'metadata' })),
          log: []
        };
      }
      return resultado;
    };
  });
  await page.getByRole('button', { name: 'Ajustes', exact: true }).click();
  await page.getByRole('button', { name: 'Permisos', exact: true }).click();
  const ajustes = page.locator('.nb-ajustes');
  await expect(ajustes).not.toContainText('.invalid');
  await ajustes.getByRole('button', { name: 'Revocar', exact: true }).click();
  await expect
    .poll(() => argumentosDe(page, 'revoke_network_consent'))
    .toEqual([
      { host: 'primero.invalid', purpose: 'metadata' },
      { host: 'segundo.invalid', purpose: 'metadata' }
    ]);
  await expect(ajustes.getByRole('button', { name: 'Revocar', exact: true })).toHaveCount(0);
});

test.describe('pantalla táctil', () => {
  test.use({ hasTouch: true });

  test('un toque central conserva el acceso directo a inmersión', async ({ page }) => {
    await page.goto('/');
    await page.getByRole('button', { name: 'Continuar', exact: true }).click();
    const superficie = page.locator('.nb-superficie').first();
    await expect(superficie).toBeVisible();
    const caja = await superficie.boundingBox();
    if (!caja) throw new Error('La superficie de lectura no tiene caja');
    await page.touchscreen.tap(caja.x + caja.width / 2, caja.y + caja.height * 0.8);
    await expect(page.getByText('Lectura inmersiva. Pulsa Escape para volver.')).toBeVisible();
  });
});
