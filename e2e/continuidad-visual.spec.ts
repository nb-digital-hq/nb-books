import { mkdir } from 'node:fs/promises';

import { expect, type Page, test } from '@playwright/test';

import { comandosPedidos, montarPuente, vistaDeEstudio } from './puente';

async function fotogramas(page: Page) {
  return page.evaluate(async () => {
    const medidas: { vacio: boolean; cargando: boolean }[] = [];
    for (let i = 0; i < 8; i += 1) {
      await new Promise(requestAnimationFrame);
      const principal = document.querySelector('main');
      medidas.push({
        vacio: !principal?.textContent?.trim(),
        cargando: Boolean(principal?.querySelector('.nb-estado-cargando, .nb-subvista-estado'))
      });
    }
    return medidas;
  });
}

test('las revisitas conservan contenido en cada fotograma y no repiten consultas de estanterías', async ({
  page
}) => {
  await montarPuente(page);
  await page.goto('/');
  await expect(page.getByRole('heading', { name: 'Cien Años de Soledad' })).toBeVisible();
  const navegar = (nombre: string) =>
    page.locator('.nb-lateral').getByRole('button', { name: nombre, exact: true }).click();
  await navegar('Biblioteca');
  for (const nombre of ['Series', 'Autores', 'Colecciones', 'Libros']) {
    await page.getByRole('tab', { name: nombre, exact: true }).click();
    await expect(page.locator('.nb-subvista-estado')).toHaveCount(0);
  }
  await navegar('Estudio');
  await expect(page.locator('main')).toContainText('Estudio');
  await navegar('Ajustes');
  await expect(page.locator('.nb-ajustes')).toBeVisible();
  const antes = (await comandosPedidos(page)).filter((c) => c === 'library_shelves').length;
  expect(antes).toBeGreaterThan(0);
  for (let vuelta = 0; vuelta < 3; vuelta += 1) {
    for (const nombre of ['Inicio', 'Biblioteca', 'Estudio', 'Ajustes']) {
      await navegar(nombre);
      expect(await fotogramas(page), nombre).toEqual(
        Array.from({ length: 8 }, () => ({ vacio: false, cargando: false }))
      );
    }
    await navegar('Biblioteca');
    for (const nombre of ['Series', 'Autores', 'Colecciones', 'Libros']) {
      await page.getByRole('tab', { name: nombre, exact: true }).click();
      expect(await fotogramas(page), nombre).toEqual(
        Array.from({ length: 8 }, () => ({ vacio: false, cargando: false }))
      );
    }
  }
  expect((await comandosPedidos(page)).filter((c) => c === 'library_shelves')).toHaveLength(antes);
});

test('capturas de las vistas y secciones para revisión visual', async ({ page }) => {
  test.setTimeout(60_000);
  test.skip(!process.env.NB_UI_QA, 'Solo genera artefactos cuando se solicita revisión visual.');
  await mkdir('/tmp/nb_books_qa', { recursive: true });
  await page.setViewportSize({ width: 1280, height: 800 });
  await montarPuente(page);
  const errores: string[] = [];
  page.on('pageerror', (error) => errores.push(error.message));
  await page.goto('/');
  await expect(page.getByRole('heading', { name: 'Cien Años de Soledad' })).toBeVisible();
  const captura = async (nombre: string) => {
    await page.evaluate(() => document.fonts.ready);
    await fotogramas(page);
    await page.screenshot({ path: `/tmp/nb_books_qa/${nombre}.png` });
  };
  const navegar = (nombre: string) =>
    page.locator('.nb-lateral').getByRole('button', { name: nombre, exact: true }).click();
  await captura('inicio');
  await navegar('Ajustes');
  await page.locator('[data-tema="sound_terciopelo_borgona"]').click();
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'sound_terciopelo_borgona');
  await page.locator('main').evaluate((el) => {
    el.scrollTop = 0;
  });
  await captura('ajustes-apariencia');
  for (const nombre of [
    'Voz',
    'Inteligencia artificial',
    'Privacidad y servicios en línea',
    'Acceso de NB Hub',
    'Almacenamiento',
    'Atajos',
    'Permisos',
    'Biblioteca',
    'Actualizaciones',
    'Diagnóstico',
    'Acerca de'
  ]) {
    await page
      .locator('.nb-ajustes-nav')
      .getByRole('button', { name: nombre, exact: true })
      .click();
    await captura(`ajustes-${nombre.toLowerCase().replaceAll(' ', '-')}`);
  }
  await page
    .locator('.nb-ajustes-nav')
    .getByRole('button', { name: 'Apariencia', exact: true })
    .click();
  for (const [nombre, id] of [
    ['Suave', 'cupertino'],
    ['Nítido', 'fluent'],
    ['Tonal', 'material']
  ]) {
    await page.getByRole('radio', { name: new RegExp(`^${nombre}`) }).click();
    await captura(`lenguaje-${id}`);
  }
  await navegar('Inicio');
  await captura('inicio-sound');
  await navegar('Biblioteca');
  for (const nombre of ['Libros', 'Series', 'Colecciones', 'Autores']) {
    await page.getByRole('tab', { name: nombre, exact: true }).click();
    await expect(page.locator('.nb-subvista-estado')).toHaveCount(0);
    await captura(`biblioteca-${nombre.toLowerCase()}`);
  }
  await navegar('Estudio');
  await captura('estudio');
  await page
    .getByRole('button', { name: /Sobre el tiempo circular/i })
    .first()
    .click();
  await captura('cuaderno');
  await vistaDeEstudio(page, /Tableros/).click();
  await page
    .getByRole('group', { name: 'Tableros' })
    .getByRole('button', { name: /Capítulo tres/i })
    .click();
  await captura('tablero');
  await page.getByRole('searchbox', { name: 'Buscar', exact: true }).fill('soledad');
  await expect(
    page.locator('.nb-resultados').getByRole('button', { name: /Cien Años de Soledad/i })
  ).toBeVisible();
  await captura('busqueda');
  await navegar('Estudio');
  for (const nombre of ['Importar', 'Dispositivos', 'Audiolibros']) {
    await page
      .locator('.nb-banner')
      .getByRole('button', {
        name:
          nombre === 'Importar'
            ? 'Añadir libros'
            : nombre === 'Audiolibros'
              ? 'Preparar audiolibros'
              : nombre,
        exact: true
      })
      .click();
    await captura(`cajon-${nombre.toLowerCase()}`);
    await page.keyboard.press('Escape');
  }
  await navegar('Tu lectura');
  await expect(page.getByRole('heading', { name: 'Tu actividad' })).toBeVisible();
  await captura('perfil');
  await navegar('Inicio');
  await page.getByRole('button', { name: 'Continuar', exact: true }).click();
  await page.locator('.nb-lector').waitFor();
  await captura('lector');
  expect(errores).toEqual([]);
});

test('los nombres del catálogo de temas siguen el idioma de la interfaz', async ({ page }) => {
  await montarPuente(page);
  await page.goto('/');
  await page.getByRole('button', { name: 'Ajustes', exact: true }).click();
  await page.getByRole('radio', { name: 'English', exact: true }).click();
  await expect(page.getByRole('radio', { name: 'Burgundy velvet', exact: true })).toBeVisible();
  await page.getByRole('radio', { name: 'Português', exact: true }).click();
  await expect(page.getByRole('radio', { name: 'Veludo borgonha', exact: true })).toBeVisible();
});

test('los retratos conservan el aviso y se invalidan al cambiar su permiso', async ({ page }) => {
  await montarPuente(page);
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
    let autorizado = false;
    let consultas = 0;
    runtime.invoke = async (comando, args) => {
      const respuesta = await invocar(comando, args);
      if (comando === 'allow_author_photos') autorizado = true;
      if (comando === 'clear_author_photos') autorizado = false;
      if (comando === 'network_report' && autorizado) {
        const informe = respuesta as { consents: unknown[] };
        const permiso = { host: 'www.wikidata.org', purpose: 'metadata', grantedAt: '' };
        return { ...informe, consents: [...informe.consents, permiso] };
      }
      if (comando !== 'author_photos_lookup') return respuesta;
      if (consultas++ === 0) await new Promise((resolver) => setTimeout(resolver, 200));
      return {
        photos: ((args?.names as string[]) ?? []).map((nombre, i) => ({
          name: nombre,
          authorId: `autor-${i}`,
          hasPhoto: autorizado,
          attribution: '',
          license: '',
          pageUrl: ''
        })),
        needsConsent: !autorizado,
        networkDisabled: false
      };
    };
  });
  const autores = async () => {
    await page
      .locator('.nb-lateral')
      .getByRole('button', { name: 'Biblioteca', exact: true })
      .click();
    await page.getByRole('tab', { name: 'Autores', exact: true }).click();
  };
  await autores();
  await expect
    .poll(
      async () => (await comandosPedidos(page)).filter((c) => c === 'author_photos_lookup').length
    )
    .toBeGreaterThan(0);
  await page.getByRole('tab', { name: 'Libros', exact: true }).click();
  await page.getByRole('tab', { name: 'Autores', exact: true }).click();
  await expect(page.locator('.nb-aviso-red')).toBeVisible();
  await page.getByRole('tab', { name: 'Libros', exact: true }).click();
  await page.getByRole('tab', { name: 'Autores', exact: true }).click();
  await expect(page.locator('.nb-aviso-red')).toBeVisible();
  await page.getByRole('button', { name: 'Ajustes', exact: true }).click();
  await page
    .locator('.nb-ajustes-nav')
    .getByRole('button', { name: 'Privacidad', exact: true })
    .click();
  const permiso = page.getByRole('listitem').filter({ hasText: 'Fotos de autores' });
  const pulsar = (accion: string) => permiso.getByRole('button', { name: accion }).click();
  await pulsar('Autorizar');
  await expect(permiso.getByRole('button', { name: 'Revocar' })).toBeVisible();
  await autores();
  await expect(page.locator('.nb-retrato-img')).toHaveCount(2);
  await expect(page.locator('.nb-aviso-red')).toHaveCount(0);
  await page.getByRole('button', { name: 'Ajustes', exact: true }).click();
  await pulsar('Revocar');
  await expect(permiso.getByRole('button', { name: 'Autorizar' })).toBeVisible();
  await autores();
  await expect(page.locator('.nb-retrato-img')).toHaveCount(0);
});

test('al reabrir un libro no se muestra un botón Continuar transitorio', async ({ page }) => {
  await montarPuente(page);
  await page.goto('/');
  await page.getByRole('button', { name: 'Continuar', exact: true }).click();
  await expect(page.locator('[data-nb-bloque]').first()).toBeVisible();

  await page.addInitScript(() => {
    const observar = new MutationObserver(() => {
      const continuar = document.querySelector('.nb-marquesina-acciones .nb-accion-principal');
      if (continuar) {
        document.documentElement.dataset.continuarTransitorio = 'true';
        observar.disconnect();
      }
    });
    observar.observe(document, { childList: true, subtree: true, characterData: true });
  });
  await page.reload();
  await expect(page.locator('[data-nb-bloque]').first()).toBeVisible();
  await expect(page.locator('[data-continuar-transitorio]')).toHaveCount(0);
});
