import { describe, expect, it } from 'vitest';

import { rejilla, renglones } from './imagen';

describe('la imagen del año', () => {
  const cabe = (r: string) => r.length <= 12;

  it('parte la frase en renglones que caben, y corta con puntos suspensivos', () => {
    expect(renglones('uno dos tres cuatro', cabe, 3)).toEqual(['uno dos tres', 'cuatro']);
    const cortada = renglones('uno dos tres cuatro cinco seis siete', cabe, 2);
    expect(cortada).toHaveLength(2);
    expect(cortada[1]).toMatch(/…$/);
    expect(cortada.every(cabe)).toBe(true);
    // Una palabra que no cabe ni sola se queda en su renglón: no se pierde.
    expect(renglones('extraordinariamente sí', cabe, 3)).toEqual(['extraordinariamente', 'sí']);
    expect(renglones('', cabe, 3)).toEqual([]);
  });

  it('las portadas caben en su hueco, sean dos o sesenta', () => {
    for (const cuantas of [1, 2, 7, 24, 60]) {
      for (const alto of [150, 420, 700]) {
        const { columnas, filas, lado } = rejilla(cuantas, 912, alto);
        expect(columnas * lado + (columnas - 1) * 16).toBeLessThanOrEqual(912);
        expect(filas * lado * 1.5 + (filas - 1) * 16).toBeLessThanOrEqual(Math.max(alto, 122));
        expect(lado).toBeGreaterThan(50);
      }
    }
  });
});
