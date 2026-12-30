import { describe, expect, it } from 'vitest';

import type { Locator, NavigationEntry } from '$lib/bindings';

import { capituloDe, PAGINAS_SIN_INDICE, tramosPreparables } from './capitulo';

function locator(href: string, position: number | null = null): Locator {
  return {
    version: 1,
    href,
    mediaType: 'application/xhtml+xml',
    locations: { fragments: [], progression: 0, totalProgression: null, position }
  } as unknown as Locator;
}

function entrada(title: string, loc: Locator, children: NavigationEntry[] = []): NavigationEntry {
  return { title, locator: loc, children };
}

describe('el capítulo de las funciones de estudio', () => {
  it('en un EPUB es el recurso en el que se lee, sin la parte de ancla', () => {
    const indice = [
      entrada('Uno', locator('c1.xhtml')),
      entrada('Dos', locator('c2.xhtml#inicio'), [entrada('Dos punto uno', locator('c2.xhtml#s1'))])
    ];
    const c = capituloDe(indice, locator('c2.xhtml#s1'));
    expect(c.hrefs).toEqual(['c2.xhtml']);
    expect(c.titulo).toBe('Dos');
    expect(c.desde).toBeNull();
  });

  it('un archivo con varios capítulos los nombra a todos', () => {
    const indice = [1, 2, 3].map((n) => entrada(`Capítulo ${n}`, locator('todo.xhtml')));
    expect(capituloDe(indice, locator('todo.xhtml')).titulo).toBe('Capítulo 1 – Capítulo 3');
  });

  it('en un PDF son las páginas hasta la siguiente entrada del índice, no el libro entero', () => {
    const indice = [
      entrada('Introducción', locator('documento', 1)),
      entrada('Capítulo 1', locator('documento', 12), [entrada('1.1', locator('documento', 15))]),
      entrada('Capítulo 2', locator('documento', 40))
    ];
    const c = capituloDe(indice, locator('documento', 13));
    expect(c).toEqual({ hrefs: ['documento'], titulo: 'Capítulo 1', desde: 12, hasta: 15 });
    expect(capituloDe(indice, locator('documento', 41)).hasta).toBeNull();
  });

  it('en un PDF sin índice es un tramo acotado desde la página actual', () => {
    const c = capituloDe([], locator('documento', 7));
    expect(c.desde).toBe(7);
    expect(c.hasta).toBe(7 + PAGINAS_SIN_INDICE);
  });
});

describe('las partes que se preparan por separado', () => {
  it('varios capítulos en un mismo archivo salen una sola vez, con su rango', () => {
    const tramos = tramosPreparables([
      entrada('Carta 1', locator('a.xhtml#c1')),
      entrada('Carta 2', locator('a.xhtml#c2'), [entrada('Posdata', locator('a.xhtml#p'))]),
      entrada('Capítulo 1', locator('b.xhtml'), [entrada('Uno', locator('b.xhtml#s1'))]),
      entrada('Parte 2', locator('b.xhtml#p2'), [entrada('Capítulo 2', locator('c.xhtml'))])
    ]);
    expect(tramos.map((t) => t.titulo)).toEqual([
      'Carta 1 – Carta 2',
      'Capítulo 1 – Parte 2',
      'Capítulo 2'
    ]);
    expect(tramos.map((t) => t.hrefs)).toEqual([['a.xhtml'], ['b.xhtml'], ['c.xhtml']]);
    expect(new Set(tramos.map((t) => t.clave)).size).toBe(tramos.length);
  });

  it('en un PDF cada entrada es su tramo de páginas, y ninguna página se queda fuera', () => {
    const tramos = tramosPreparables([
      entrada('Uno', locator('/', 1), [entrada('Uno punto uno', locator('/', 4))]),
      entrada('Dos', locator('/', 9)),
      entrada('Dos bis', locator('/', 9))
    ]);
    expect(tramos.map((t) => [t.titulo, t.desde, t.hasta])).toEqual([
      ['Uno', 1, 4],
      ['Uno punto uno', 4, 9],
      ['Dos – Dos bis', 9, null]
    ]);
    expect(new Set(tramos.map((t) => t.clave)).size).toBe(3);
  });
});
