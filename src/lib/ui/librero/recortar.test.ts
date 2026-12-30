import { describe, expect, it } from 'vitest';
import { primeras, recortar } from './recortar';

/** Un lomo donde caben tantas letras. */
function lomo(titulo: string, caben: number) {
  const l = {
    titulo,
    texto: titulo,
    caben,
    poner: (t: string) => {
      l.texto = t;
    },
    seSale: () => l.texto.length > l.caben
  };
  return l;
}

describe('los títulos en dos renglones', () => {
  it('dicen que siguen cuando no caben, y se quedan enteros cuando sí', () => {
    const largo = lomo('El sabueso de los Baskerville (Ed. ilustrada)', 24);
    const corto = lomo('Cementerio de animales', 24);
    recortar([largo, corto]);
    expect(largo.texto).toBe('El sabueso de los…');
    expect(corto.texto).toBe('Cementerio de animales');
  });

  it('aprovechan todas las palabras que entran', () => {
    const t = lomo('uno dos tres cuatro cinco seis siete', 20);
    recortar([t]);
    expect(t.texto).toBe('uno dos tres cuatro…');
  });

  it('vuelven a empezar desde el título entero si el lomo cambia', () => {
    const t = lomo('En las montañas de la locura', 16);
    recortar([t]);
    expect(t.texto).toBe('En las montañas…');
    t.caben = 40;
    recortar([t]);
    expect(t.texto).toBe('En las montañas de la locura');
  });

  it('una sola palabra que no cabe se deja como está', () => {
    const t = lomo('Supercalifragilístico', 5);
    recortar([t]);
    expect(t.texto).toBe('Supercalifragilístico');
  });

  it('no dejan un paréntesis ni una coma colgando', () => {
    expect(primeras(['Dune,', 'II'], 1)).toBe('Dune…');
    expect(primeras(['Emma', '(', 'x)'], 2)).toBe('Emma…');
  });
});
