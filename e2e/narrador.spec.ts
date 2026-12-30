import { expect, type Page, test } from '@playwright/test';

import {
  abrirNarrando,
  panelDeVoz,
  ponerAjustes,
  ponerVozDelSistema,
  tapado,
  texto
} from './narrando';
import { llamadasA, montarPuente } from './puente';

const ESQUINAS = ['arriba-izquierda', 'arriba-derecha', 'abajo-izquierda', 'abajo-derecha'];

const foto = async (page: Page, nombre: string) => {
  if (process.env.NB_VISTA)
    await page.screenshot({ path: `${process.env.NB_VISTA}/${nombre}.png` });
};

/** Lo que se sale de su sitio, se corta o queda en una columna de letras. */
const malPuesto = (raiz: Element) => {
  const sitio = raiz.getBoundingClientRect();
  return [...raiz.querySelectorAll('span, button, h3, p, summary')].flatMap((e) => {
    const caja = e.getBoundingClientRect();
    const dice = (e.textContent ?? '').trim();
    if (!caja.width || !dice || e.closest('[popover]')) return [];
    if (caja.right > sitio.right + 1) return [`se sale: ${dice}`];
    if (e.childElementCount) return [];
    const cortado = e.scrollWidth > e.clientWidth + 1 && getComputedStyle(e).overflowX === 'hidden';
    if (cortado) return [`se corta: ${dice}`];
    return dice.length > 2 && caja.height > caja.width * 2 ? [`en columna: ${dice}`] : [];
  });
};

test.describe('en una esquina, el texto rodea al narrador', () => {
  for (const paginado of [false, true])
    for (const esquina of ESQUINAS)
      test(`${esquina}, ${paginado ? 'por páginas' : 'en continuo'}`, async ({ page }) => {
        await abrirNarrando(page, { esquina }, { book_pagination: paginado ? 'paged' : 'scroll' });
        const libro = page.locator('.nb-superficie');
        await expect(libro).toHaveAttribute('data-paginado', String(paginado));
        const comoEra = await texto(page);
        await expect.poll(async () => (await tapado(page)).tapados).toBe(0);
        await foto(page, `esquina-${esquina}-${paginado ? 'paginas' : 'continuo'}`);

        let conTexto = 0;
        for (let paso = 0; paso < 8; paso++) {
          await libro.evaluate((e, pag) => {
            if (pag) e.scrollLeft += e.clientWidth;
            else e.scrollTop += 137;
          }, paginado);
          await page.waitForTimeout(40);
          const ve = await tapado(page);
          expect(ve.tapados, `paso ${paso}`).toBe(0);
          if (ve.alLado > 0) conTexto += 1;
        }
        // Lo rodea: a su altura sigue habiendo renglones.
        expect(conTexto).toBeGreaterThan(4);
        // Y el texto, que es donde se anclan las marcas, no cambia ni en una letra.
        expect(await texto(page)).toBe(comoEra);
        if (paginado) {
          // Cada página empieza en su sitio y no sobra ninguna en blanco.
          const fin = await libro.evaluate((e) => {
            e.scrollLeft = e.scrollWidth;
            const m = e.getBoundingClientRect();
            const ps = [...e.querySelectorAll('.nb-texto p')];
            const r = ps.at(-1)?.getClientRects();
            const u = r?.[r.length - 1];
            return {
              resto: e.scrollLeft % e.clientWidth,
              seVe: Boolean(u && u.left >= m.left && u.right <= m.right)
            };
          });
          expect(fin).toEqual({ resto: 0, seVe: true });
          expect((await tapado(page)).tapados).toBe(0);
        }
      });
});

test('una lámina ancha se queda al lado del cuadro y no salta por debajo', async ({ page }) => {
  await abrirNarrando(page, { esquina: 'arriba-izquierda' }, { book_pagination: 'scroll' });
  // Pasado el arranque: mientras va a la primera frase, la vista la lleva la voz.
  await page.waitForTimeout(900);
  await page.locator('.nb-superficie').evaluate((e) => {
    for (let vez = 0; vez < 4; vez++) {
      const lamina = e.querySelector('figure')?.getBoundingClientRect();
      e.scrollTop += (lamina?.top ?? 0) - e.getBoundingClientRect().top - 24;
    }
  });
  await page.waitForTimeout(500);
  await foto(page, 'lamina');
  const caja = async (cual: string) => {
    const c = await page.locator(cual).first().boundingBox();
    if (!c) throw new Error(`No se ve ${cual}`);
    return c;
  };
  const [lamina, cuadro] = [await caja('figure img'), await caja('.nb-lectura-narrador')];
  expect(lamina.y).toBeLessThan(cuadro.y + cuadro.height);
  expect(lamina.x).toBeGreaterThanOrEqual(cuadro.x + cuadro.width);
  expect(lamina.width).toBeGreaterThan(200);
});

/** Lo que hace un equipo ocupado: el hilo se queda parado a ratos. */
const tirones = (page: Page) =>
  page.evaluate(() => {
    const fin = performance.now() + 4000;
    const tiron = () => {
      const t = performance.now();
      while (performance.now() - t < 380);
      if (performance.now() < fin) setTimeout(tiron, 60);
    };
    setTimeout(tiron, 60);
  });

for (const ocupado of [false, true]) {
  test(`al seguir tras una pausa vuelve a la frase, y el cuadro no la deja cortada${
    ocupado ? ', también a tirones' : ''
  }`, async ({ page }) => {
    test.setTimeout(ocupado ? 90_000 : 30_000);
    await ponerVozDelSistema(page, 60_000);
    await abrirNarrando(
      page,
      { esquina: 'arriba-izquierda' },
      { book_pagination: 'scroll' },
      { narrado: false },
      'Leer en voz alta'
    );
    const barra = page.locator('.nb-barra-lectura');
    const callar = barra.getByRole('button', { name: 'Pausar lectura en voz alta' });
    await callar.click();
    for (const cuanto of [610, 1290, 2070]) {
      await page.locator('.nb-superficie').evaluate((e, y) => e.scrollTo(0, y), cuanto);
      await page.waitForTimeout(500);
      if (ocupado) await tirones(page);
      await barra.getByRole('button', { name: 'Leer en voz alta' }).click();
      // Lo que tarda el viaje depende del equipo: cuenta dónde acaba.
      await page.waitForTimeout(1500);
      const falta = () =>
        page.evaluate(() => {
          const m = document.querySelector('.nb-superficie')?.getBoundingClientRect();
          const c = document.querySelector('.nb-dicho')?.getBoundingClientRect();
          return m && c ? Math.round(c.top - m.top) : -999;
        });
      await expect.poll(falta, { message: `desde ${cuanto}` }).toBeGreaterThanOrEqual(0);
      await callar.click();
    }
  });
}

test('quien mueve la página mientras va a la frase se queda donde la deja', async ({ page }) => {
  await ponerVozDelSistema(page, 60_000);
  await abrirNarrando(
    page,
    { esquina: 'arriba-izquierda' },
    { book_pagination: 'scroll' },
    { narrado: false },
    'Leer en voz alta'
  );
  const barra = page.locator('.nb-barra-lectura');
  await barra.getByRole('button', { name: 'Pausar lectura en voz alta' }).click();
  const superficie = page.locator('.nb-superficie');
  await superficie.evaluate((e) => e.scrollTo(0, 1290));
  await page.waitForTimeout(500);
  await barra.getByRole('button', { name: 'Leer en voz alta' }).click();
  await page.waitForTimeout(900);
  const c = await superficie.boundingBox();
  if (!c) throw new Error('No se ve el texto');
  await page.mouse.move(c.x + c.width / 2, c.y + c.height / 2);
  await page.mouse.wheel(0, 420);
  await page.waitForTimeout(700);
  const donde = () => superficie.evaluate((e) => Math.round(e.scrollTop));
  const quedo = await donde();
  await page.waitForTimeout(1500);
  expect(Math.abs((await donde()) - quedo)).toBeLessThan(3);
});

test('arrastrado, se queda en la esquina más cercana y se recuerda', async ({ page }) => {
  await abrirNarrando(page, { esquina: 'abajo-derecha' });
  const quien = page.locator('.nb-lectura-narrador');
  const libro = (await page.locator('.nb-superficie').boundingBox()) as { x: number; y: number };
  const caja = (await quien.boundingBox()) as { x: number; y: number };
  await page.mouse.move(caja.x + 60, caja.y + 60);
  await page.mouse.down();
  await page.mouse.move(libro.x + 200, libro.y + 120, { steps: 8 });
  await page.mouse.up();
  await expect(page.locator('.nb-lectura')).toHaveAttribute('data-esquina', 'arriba-izquierda');
  await expect.poll(async () => (await quien.boundingBox())?.x).toBeLessThan(libro.x + 40);
  await expect.poll(async () => (await tapado(page)).tapados).toBe(0);
  const guardado = (await llamadasA(page, 'update_setting')) as { key: string; value: string }[];
  expect(guardado.filter((g) => g.key === 'narrator_stage').at(-1)?.value).toContain(
    '"esquina":"arriba-izquierda"'
  );
});

for (const lado of ['izquierda', 'derecha'])
  test(`en un PDF no tapa la página: se queda en el margen, a la ${lado}`, async ({ page }) => {
    await ponerVozDelSistema(page);
    await abrirNarrando(
      page,
      { esquina: `abajo-${lado}` },
      {},
      { pdf: true, narrado: false },
      'Leer en voz alta'
    );
    await expect
      .poll(async () => {
        const [libro, quien] = await Promise.all([
          page.locator('.nb-superficie').boundingBox(),
          page.locator('.nb-lectura-narrador').boundingBox()
        ]);
        if (!libro || !quien) return false;
        return lado === 'derecha'
          ? quien.x >= libro.x + libro.width - 1
          : quien.x + quien.width <= libro.x + 1;
      })
      .toBe(true);
    await foto(page, `esquina-pdf-${lado}`);
  });

test('la voz no se calla al acabar el capítulo: pasa al siguiente y sigue', async ({ page }) => {
  await ponerVozDelSistema(page, 60);
  await montarPuente(page, { capitulos: 3, capitulo: '<p>Una frase.</p><p>Y otra más.</p>' });
  await page.goto('/');
  await page.getByRole('button', { name: 'Continuar' }).click();
  await expect(page.getByText('Una frase.')).toBeVisible();
  await page.keyboard.press('v');
  await panelDeVoz(page).getByRole('button', { name: 'Leer en voz alta' }).click();
  // Dos frases en cada uno de los tres capítulos.
  await expect
    .poll(() => page.evaluate(() => (globalThis as unknown as { __dichas: string[] }).__dichas))
    .toEqual(Array.from({ length: 3 }, () => ['Una frase.', 'Y otra más.']).flat());
  const apuntado = (await llamadasA(page, 'save_progress')) as { locator: { href: string } }[];
  expect(apuntado.at(-1)?.locator.href).toBe('c3.xhtml');
  // Y al acabar el libro, se para.
  await expect(panelDeVoz(page).getByRole('button', { name: 'Leer en voz alta' })).toBeVisible();
});

for (const modo of ['scroll', 'paged'])
  for (const esquina of ['arriba-izquierda', 'abajo-derecha'])
    test(`la frase que suena queda siempre a la vista: ${esquina}, ${modo}`, async ({ page }) => {
      test.slow();
      await ponerVozDelSistema(page, 900);
      await abrirNarrando(
        page,
        { esquina, tamano: 'grande' },
        { book_pagination: modo },
        { narrado: false },
        'Leer en voz alta'
      );
      const vistas: string[] = [];
      for (let i = 0; i < 16; i++) {
        await page.waitForTimeout(450);
        vistas.push(
          await page.evaluate(() => {
            const m = document.querySelector('.nb-superficie')?.getBoundingClientRect();
            const c = document.querySelector('.nb-dicho')?.getBoundingClientRect();
            const q = document.querySelector('.nb-lectura-narrador')?.getBoundingClientRect();
            if (!m || !c || !q) return 'sin señalar';
            if (
              c.top < m.top - 1 ||
              c.top > m.bottom - 8 ||
              c.left < m.left - 1 ||
              c.left > m.right
            )
              return 'fuera';
            const tapada =
              c.right > q.left + 1 &&
              c.left < q.right - 1 &&
              c.bottom > q.top + 1 &&
              c.top < q.bottom - 1;
            return tapada ? 'tapada' : 'bien';
          })
        );
      }
      // Mientras el libro se desplaza hasta la siguiente puede haber una de paso.
      expect(vistas.filter((v) => v !== 'bien').length, vistas.join(' ')).toBeLessThanOrEqual(2);
    });

// Con «En una esquina» elegida, «Dónde» quedaba escrito letra a letra y la opción se salía.
for (const [idioma, donde] of [
  ['es', 'Dónde'],
  ['en', 'Where'],
  ['pt', 'Onde']
] as const)
  for (const [letra, escala] of [
    ['inter', 1],
    ['fira-sans', 1],
    ['atkinson-hyperlegible', 1.5]
  ] as const)
    test(`las opciones del narrador caben en su panel: ${idioma}, ${letra} ×${escala}`, async ({
      page
    }) => {
      await montarPuente(page, { narrado: true });
      await ponerAjustes(page, {
        language: idioma,
        ui_font_family: letra,
        font_scale: escala,
        narrator_stage: JSON.stringify({ visible: true, colocacion: 'cuadro' })
      });
      await page.goto('/');
      await page.getByRole('button', { name: /^Continu(ar|e)$/ }).click();
      await expect(page.locator('.nb-superficie')).toBeVisible();
      await page.keyboard.press('v');
      const opciones = page.locator('.nb-ajustes-narrador');
      const fila = opciones.locator('.nb-fila', { hasText: donde }).first();
      for (let i = 0; i < 4; i++) {
        await fila.locator('.nb-menu-gatillo').click();
        await page.getByRole('option').nth(i).click();
        await foto(page, `panel-${idioma}-${letra}-${i}`);
        expect(await opciones.evaluate(malPuesto), `opción ${i}`).toEqual([]);
      }
    });
