import { expect, type Page, test } from '@playwright/test';

import { ponerAjustes } from './narrando';
import { montarPuente } from './puente';

const FRASES = [
  'El faro llevaba diez años apagado, pero los barcos seguían evitando las rocas del cabo.',
  'La lluvia caía sobre el muelle desde hacía tres días.',
  'Clara encontró la carta debajo de la puerta y no la abrió hasta la noche.'
];
const CAPITULO = Array.from({ length: 60 }, (_, i) => {
  const cuerpo = Array.from({ length: 1 + ((i * 7) % 6) }, (_, j) => FRASES[(i + j) % 3]);
  return `<p>Párrafo ${i}. ${cuerpo.join(' ')}</p>`;
}).join('');

/** Los números de los párrafos que se ven. */
const aLaVista = (page: Page) =>
  page.evaluate(() => {
    const m = (document.querySelector('.nb-superficie') as HTMLElement).getBoundingClientRect();
    const seVe = (r: DOMRect) =>
      r.right > m.left + 2 && r.left < m.right - 2 && r.bottom > m.top && r.top < m.bottom;
    return [...document.querySelectorAll('.nb-texto p')]
      .filter((p) => [...p.getClientRects()].some(seVe))
      .map((p) => Number.parseInt(p.textContent?.slice(8) ?? '', 10));
  });

for (const modo of ['paged', 'scroll']) {
  test(`cambiar la ventana no mueve de párrafo (${modo})`, async ({ page }) => {
    await montarPuente(page, { capitulo: CAPITULO });
    await ponerAjustes(page, { book_pagination: modo });
    await page.setViewportSize({ width: 1400, height: 900 });
    await page.goto('/');
    await page.getByRole('button', { name: 'Continuar' }).click();
    await expect(page.locator('.nb-superficie')).toBeVisible();
    await page.mouse.move(700, 450);
    for (let i = 0; i < 4; i += 1) {
      if (modo === 'paged') await page.keyboard.press('ArrowRight');
      else await page.mouse.wheel(0, 700);
      await page.waitForTimeout(150);
    }
    // El reposo tras el que se apunta por dónde se va.
    await page.waitForTimeout(600);
    const leyendo = (await aLaVista(page))[0] as number;
    expect(leyendo).toBeGreaterThan(5);

    const tamanos = [
      [900, 700],
      [1400, 900],
      [760, 900],
      [640, 700],
      [1400, 900]
    ] as const;
    for (const [width, height] of tamanos) {
      await page.setViewportSize({ width, height });
      await page.waitForTimeout(600);
      expect(await aLaVista(page), `${width} × ${height}`).toContain(leyendo);
    }
  });
}
