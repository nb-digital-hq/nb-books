import { describe, expect, it } from 'vitest';

import type { BookWorld, Locator } from '$lib/bindings';

import { arcos, companiaDe, plano, senalar } from './mundo';

const LOCATOR = { version: 1, href: 'c1' } as unknown as Locator;

const MUNDO: BookWorld = {
  names: ['José Arcadio', 'Úrsula', 'Macondo'].map((name) => ({
    name,
    mentions: 3,
    strip: [3],
    first: LOCATOR,
    merged: []
  })),
  links: [
    { a: 0, b: 2, together: 8 },
    { a: 0, b: 1, together: 4 },
    { a: 1, b: 2, together: 2 }
  ],
  until: 1,
  hidden: []
};

describe('quién es quién', () => {
  it('dice con quién sale cada uno, de más a menos', () => {
    expect(companiaDe(MUNDO, 1)).toEqual([
      { indice: 0, juntos: 4 },
      { indice: 2, juntos: 2 }
    ]);
    expect(companiaDe(MUNDO, 9)).toEqual([]);
  });

  it('las líneas salen y vuelven en su fila, y ninguna se sale del hueco', () => {
    const lineas = arcos(MUNDO, 40, 60);
    expect(lineas[1]?.trazo).toMatch(/^M0 20C/);
    expect(lineas[1]?.trazo).toMatch(/ 0 60$/);
    expect(lineas.map((l) => l.peso)).toEqual([1, 0.5, 0.25]);
    for (const { trazo } of lineas) {
      const control = Number(/C([\d.]+)/.exec(trazo)?.[1]);
      expect(control * 0.75).toBeLessThanOrEqual(58.1);
    }
  });

  it('busca y señala sin distinguir tildes, y no dentro de otra palabra', () => {
    expect(plano(' ÚRSULA ')).toBe('ursula');
    expect(senalar('Ursula vio a Úrsula y a Ursulina.', ['Úrsula'])).toEqual([
      { texto: 'Ursula', nombre: true },
      { texto: ' vio a ', nombre: false },
      { texto: 'Úrsula', nombre: true },
      { texto: ' y a Ursulina.', nombre: false }
    ]);
    // El más largo gana: un nombre dentro de otro no lo parte.
    expect(senalar('José Arcadio', ['José', 'José Arcadio'])).toEqual([
      { texto: 'José Arcadio', nombre: true }
    ]);
    expect(senalar('nadie', [])).toEqual([{ texto: 'nadie', nombre: false }]);
  });
});
