import { describe, expect, it } from 'vitest';

import { interpretarHex, relacionDeContraste, UMBRAL_TEXTO } from './contraste';
import { paletaDeConMetadatos } from './paleta';
import { TEMAS_SUITE } from './temas';

type Color = NonNullable<ReturnType<typeof interpretarHex>>;

/** Lo que pinta `--nb-velo` en `app.css`. */
const PARTE_DEL_ACENTO = 0.16;

const mezcla = (a: Color, b: Color, parte: number): Color => ({
  r: a.r * parte + b.r * (1 - parte),
  g: a.g * parte + b.g * (1 - parte),
  b: a.b * parte + b.b * (1 - parte)
});

/*
 * Las piezas grandes -Hoy, el audiolibro en curso, la autoría, el Perfil- llevan un
 * color detrás de texto normal. Con `primary-container` el texto no se leía en 94 de
 * los 100 temas.
 */
describe('el texto se lee sobre las piezas grandes en los cien temas', () => {
  const colores = TEMAS_SUITE.map((tema) => {
    const { variables } = paletaDeConMetadatos(
      { tema: tema.id, altoContraste: false } as never,
      false
    );
    const de = (nombre: string) => interpretarHex(variables[`--m3c-${nombre}`] ?? '') as Color;
    return { id: tema.id, de };
  });

  it.each(['on-surface', 'on-surface-variant'])('%s sobre el velo', (texto) => {
    const mal = colores.filter(({ de }) => {
      const velo = mezcla(de('primary'), de('surface-container'), PARTE_DEL_ACENTO);
      return relacionDeContraste(de(texto), velo) < UMBRAL_TEXTO;
    });
    expect(mal.map(({ id }) => id)).toEqual([]);
  });

  it('las frases del audiolibro que aún no han sonado, en lo más teñido', () => {
    const mal = colores.filter(({ de }) => {
      const frase = mezcla(de('on-surface'), de('surface'), 0.64);
      const fondo = mezcla(de('primary'), de('surface-container-low'), PARTE_DEL_ACENTO);
      return relacionDeContraste(frase, fondo) < 3;
    });
    expect(mal.map(({ id }) => id)).toEqual([]);
  });

  it('on-primary-container sobre la portada de «Tu año»', () => {
    const mal = colores.filter(
      ({ de }) =>
        relacionDeContraste(de('on-primary-container'), de('primary-container')) < UMBRAL_TEXTO
    );
    expect(mal.map(({ id }) => id)).toEqual([]);
  });
});
