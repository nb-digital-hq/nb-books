import { describe, expect, it } from 'vitest';

import { enLaFrase, reloj, tituloDeCapitulo, tramoEn, volumenAlDormir } from './audiolibro';

describe('escuchar un audiolibro', () => {
  const tramos = [
    { startMs: 0, endMs: 1000 },
    { startMs: 1000, endMs: 2500 },
    { startMs: 4000, endMs: 5000 }
  ];

  it('sabe qué frase suena, y que en un hueco no suena ninguna', () => {
    expect(tramoEn(tramos, 0)).toBe(0);
    expect(tramoEn(tramos, 1000)).toBe(1);
    expect(tramoEn(tramos, 3000)).toBe(-1);
    expect(tramoEn(tramos, 9000)).toBe(-1);
    expect(tramoEn([], 0)).toBe(-1);
  });

  it('abre el libro por la frase que suena, y por la marca si no se sabe cuál es', () => {
    const marca = {
      version: 1,
      href: 'a.xhtml',
      mediaType: 'application/xhtml+xml',
      title: 'Uno',
      locations: { fragments: ['#char=10'], progression: 0.1 },
      text: null
    };
    const linea = { ordinal: 3, startMs: 0, endMs: 9, text: 'Dos.', paragraph: false, offset: 42 };
    expect(enLaFrase(marca, linea)).toEqual({
      ...marca,
      locations: { fragments: ['#char=42'], progression: 0.1 },
      text: { highlight: 'Dos.' }
    });
    expect(enLaFrase(marca, { ...linea, offset: null })).toBe(marca);
    expect(enLaFrase(marca, null)).toBe(marca);
  });

  it('escribe el tiempo como un reloj', () => {
    expect(reloj(0)).toBe('0:00');
    expect(reloj(129_999)).toBe('2:09');
    expect(reloj(3_729_000)).toBe('1:02:09');
  });

  it('quita el pie de ilustración pegado al capítulo y no toca lo demás', () => {
    expect(tituloDeCapitulo('Piling up the fire. CHAPTER XI.')).toBe('CHAPTER XI');
    expect(tituloDeCapitulo('CHAPTER II.')).toBe('CHAPTER II.');
    expect(tituloDeCapitulo('Capítulo 3. La casa')).toBe('Capítulo 3. La casa');
    expect(tituloDeCapitulo('  La   casa ')).toBe('La casa');
  });

  it('se duerme bajando la voz y no de golpe', () => {
    expect(volumenAlDormir(60_000)).toBe(1);
    expect(volumenAlDormir(6000)).toBe(0.5);
    expect(volumenAlDormir(-1)).toBe(0);
  });
});
