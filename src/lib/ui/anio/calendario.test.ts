import { describe, expect, it } from 'vitest';

import { casillas, meses, niveles } from './calendario';

describe('el calendario del año', () => {
  it('coloca cada día en su semana, con el lunes arriba', () => {
    const anio = casillas(
      2026,
      Array.from({ length: 365 }, () => 0)
    );
    // El 1 de enero de 2026 fue jueves.
    expect(anio[0]).toMatchObject({ fecha: '2026-01-01', semana: 0, dia: 3 });
    expect(anio[4]).toMatchObject({ fecha: '2026-01-05', semana: 1, dia: 0 });
    expect(anio.at(-1)).toMatchObject({ fecha: '2026-12-31', semana: 52, dia: 3 });
    const inicio = meses(anio);
    expect(inicio).toHaveLength(12);
    expect(inicio[1]).toEqual({ mes: 1, semana: 4 });
  });

  it('cuenta el 29 de febrero', () => {
    const anio = casillas(
      2024,
      Array.from({ length: 366 }, () => 0)
    );
    expect(anio[59]?.fecha).toBe('2024-02-29');
    expect(anio.at(-1)?.fecha).toBe('2024-12-31');
  });

  it('un día larguísimo no apaga los demás', () => {
    const nivel = niveles([0, 10, 20, 30, 40, 600]);
    expect(nivel(0)).toBe(0);
    expect(nivel(10)).toBe(1);
    expect(nivel(40)).toBe(3);
    expect(nivel(600)).toBe(4);
    // Con un solo día, ese día se ve.
    expect(niveles([0, 5])(5)).toBeGreaterThan(0);
  });
});
