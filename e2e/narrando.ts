import { expect, type Page } from '@playwright/test';

import { montarPuente } from './puente';

const FRASES = [
  'El faro llevaba diez años apagado, pero los barcos seguían evitando las rocas.',
  'La lluvia caía sobre el muelle desde hacía tres días.',
  'Nadie en el pueblo recordaba quién había plantado el primer almendro de la plaza.',
  'Clara encontró la carta debajo de la puerta y no la abrió hasta la noche.'
];
const parrafo = (i: number, frases = 5) =>
  Array.from({ length: frases }, (_, j) => FRASES[(i + j) % FRASES.length]).join(' ');
const FOTO =
  'data:image/svg+xml;utf8,' +
  encodeURIComponent(
    '<svg xmlns="http://www.w3.org/2000/svg" width="500" height="260"><rect width="500" height="260" fill="teal"/></svg>'
  );
/** Más ancha que la página y con su pie, dentro de una figura que el libro sangra. */
const LAMINA = `<figure style="margin:0 40px"><img src="${FOTO.replaceAll('500', '1600').replaceAll('260', '900')}" alt="La costa"/><figcaption>La costa, vista desde el faro</figcaption></figure>`;
const CAPITULO = `<h1>El faro</h1>${Array.from({ length: 24 }, (_, i) =>
  i % 6 === 2
    ? `<p>${parrafo(i)}</p>${i % 4 ? `<p><img src="${FOTO}" alt="El muelle"/></p>` : LAMINA}`
    : i % 7 === 3
      ? `<blockquote><p>${parrafo(i, 3)}</p></blockquote>`
      : `<p>${parrafo(i)}</p>`
).join('')}`;

/** Preferencias guardadas de antes, sobre las que trae el simulador. */
export async function ponerAjustes(page: Page, valores: Record<string, unknown>) {
  await page.addInitScript((puestos) => {
    type Ajuste = { key: string; value: unknown };
    const runtime = (
      window as unknown as {
        __TAURI_INTERNALS__: { invoke: (comando: string, args?: unknown) => Promise<unknown> };
      }
    ).__TAURI_INTERNALS__;
    const invocar = runtime.invoke;
    runtime.invoke = async (comando, args) => {
      const respuesta = await invocar(comando, args);
      if (comando !== 'settings_snapshot') return respuesta;
      const suyos = Object.entries(puestos).map(([key, value]) => ({ key, value, plane: 'book' }));
      return [...(respuesta as Ajuste[]).filter((a) => !(a.key in puestos)), ...suyos];
    };
  }, valores);
}

export const panelDeVoz = (page: Page) =>
  page.getByRole('complementary', { name: 'Lectura en voz alta' });

/** Un sintetizador como el de Windows o macOS, que tarda `ms` en cada frase. */
export async function ponerVozDelSistema(page: Page, ms = 60_000) {
  await page.addInitScript((tarda) => {
    const dichas: string[] = [];
    class Enunciado {
      onstart: (() => void) | null = null;
      onend: (() => void) | null = null;
      constructor(readonly text: string) {}
    }
    Object.assign(globalThis, { SpeechSynthesisUtterance: Enunciado, __dichas: dichas });
    Object.defineProperty(globalThis, 'speechSynthesis', {
      value: {
        getVoices: () => [{ voiceURI: 'elena', name: 'Elena', lang: 'es-ES' }],
        addEventListener: () => {},
        removeEventListener: () => {},
        cancel: () => {},
        speak: (e: Enunciado) => {
          dichas.push(e.text);
          setTimeout(() => e.onstart?.(), 5);
          setTimeout(() => e.onend?.(), tarda);
        }
      }
    });
  }, ms);
}

export async function abrirNarrando(
  page: Page,
  escenario: Record<string, unknown>,
  ajustes: Record<string, unknown> = {},
  opciones: Parameters<typeof montarPuente>[1] = {},
  escuchar = 'Escuchar desde donde voy'
) {
  await montarPuente(page, { narrado: true, capitulo: CAPITULO, ...opciones });
  await ponerAjustes(page, {
    narrator_stage: JSON.stringify({ visible: true, colocacion: 'cuadro', ...escenario }),
    ...ajustes
  });
  await page.goto('/');
  await page.getByRole('button', { name: 'Continuar' }).click();
  await expect(page.locator('.nb-superficie')).toBeVisible();
  await page.keyboard.press('v');
  await panelDeVoz(page).getByRole('button', { name: escuchar }).click();
  await page.keyboard.press('Escape');
  await expect(page.locator('.nb-lectura .nb-narrador')).toBeVisible();
}

/** Renglones e imágenes que se ven y que quedan debajo del narrador, y cuántos hay en total. */
export const tapado = (page: Page) =>
  page.evaluate(async () => {
    // En el fotograma, que es lo que se pinta: fuera de él, un desplazamiento suave puede
    // haberse movido ya sin que la página se haya enterado.
    await new Promise(requestAnimationFrame);
    const quien = document.querySelector('.nb-lectura-narrador')?.getBoundingClientRect();
    const libro = document.querySelector('.nb-superficie') as HTMLElement;
    const m = libro.getBoundingClientRect();
    if (!quien) return { tapados: -1, alLado: 0, vistos: 0 };
    const cajas: DOMRect[] = [];
    for (const b of libro.querySelectorAll('h1, p')) {
      const r = document.createRange();
      r.selectNodeContents(b);
      cajas.push(...r.getClientRects());
    }
    for (const i of libro.querySelectorAll('img')) cajas.push(i.getBoundingClientRect());
    const vistos = cajas.filter(
      (c) =>
        c.width > 1 && c.bottom > m.top && c.top < m.bottom && c.right > m.left && c.left < m.right
    );
    const pisa = (c: DOMRect) => c.bottom > quien.top + 1 && c.top < quien.bottom - 1;
    return {
      tapados: vistos.filter((c) => pisa(c) && c.right > quien.left + 1 && c.left < quien.right - 1)
        .length,
      alLado: vistos.filter(pisa).length,
      vistos: vistos.length
    };
  });

export const texto = (page: Page) =>
  page.evaluate(() => {
    const libro = document.querySelector('.nb-texto') as HTMLElement;
    return [...libro.querySelectorAll('[data-nb-bloque]')].map((b) => b.textContent).join('\n');
  });
