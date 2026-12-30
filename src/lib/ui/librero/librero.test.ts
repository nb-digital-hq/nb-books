import { describe, expect, it } from 'vitest';

import { ADORNOS } from './adornos';
import { DECORACIONES, escribirAspecto, leerAspecto } from './aspecto';
import { contraste, dominantes, type Rgb, tintasDe, tintasDeTela } from './color';
import {
  AIRE,
  type Balda,
  cabeElAutor,
  GROSOR_MEDIO,
  grosorDe,
  HUECO,
  type Lomo,
  lomoDe,
  RECUESTO,
  repartir
} from './librero';

const rgb = (t: string) =>
  (t.match(/[0-9a-f]{2}/g) ?? []).map((x) => Number.parseInt(x, 16)) as unknown as Rgb;
const lomos = (n: number, ancho = 40): Lomo[] =>
  Array.from({ length: n }, () => ({ ancho, alto: 180, encuadernacion: 'lisa' }));
const librosDe = (b: Balda) => b.piezas.flatMap((p) => (p.tipo === 'libro' ? [p.indice] : []));

describe('el lomo', () => {
  it('engorda con lo largo que es el libro, sin salirse de sus topes', () => {
    const anchos = [1, 49, 300, 900, 1451, 90_000].map(grosorDe);
    expect(anchos).toEqual([...anchos].sort((a, b) => a - b));
    expect(new Set(anchos.slice(1, 5)).size).toBe(4);
    expect(anchos.at(-1)).toBe(88);
  });

  it('es de grosor medio si no se sabe lo largo que es', () => {
    expect(grosorDe(undefined)).toBe(GROSOR_MEDIO);
  });

  it('es igual en todos los tomos de una serie', () => {
    const tomo = (editionId: string) => lomoDe({ editionId, seriesTitle: 'La Serie' }, 300);
    expect(tomo('a')).toEqual(tomo('b'));
  });

  it('y todos caben de pie en la balda', () => {
    for (let i = 0; i < 200; i += 1) {
      const { alto } = lomoDe({ editionId: `e${i}`, seriesTitle: null }, 1);
      // Con sitio para que el elegido salga y asome su cinta.
      expect(alto).toBeLessThanOrEqual(HUECO - 20);
    }
    for (const a of Object.values(ADORNOS)) expect(a.alto).toBeLessThan(HUECO);
  });
});

describe('las baldas', () => {
  it.each([360, 500, 866, 1400, 2400])('reparten todos los libros en orden, a %i px', (ancho) => {
    for (const decoracion of DECORACIONES) {
      const baldas = repartir(lomos(97), ancho, decoracion);
      expect(baldas.flatMap(librosDe)).toEqual(Array.from({ length: 97 }, (_, i) => i));
    }
  });

  it('nunca pasan del ancho del mueble', () => {
    const varios = Array.from({ length: 80 }, (_, i) => lomos(1, 24 + ((i * 17) % 64))[0] as Lomo);
    for (const ancho of [460, 700, 1111]) {
      for (const { piezas } of repartir(varios, ancho, 'mixta')) {
        const suma = piezas.reduce(
          (n, p) =>
            p.tipo === 'adorno'
              ? n + ADORNOS[p.nombre].ancho + AIRE * 2
              : n + (varios[p.indice] as Lomo).ancho + (p.recostado ? RECUESTO : 0),
          0
        );
        expect(suma).toBeLessThanOrEqual(ancho);
      }
    }
  });

  it('sin decoración no llevan ningún adorno', () => {
    const baldas = repartir(lomos(30), 900, 'ninguna', 6);
    expect(baldas.length).toBe(6);
    expect(baldas.flatMap((b) => b.piezas).every((p) => p.tipo === 'libro')).toBe(true);
  });

  it('completan el mueble hasta llenar la pantalla', () => {
    expect(repartir([], 900, 'plantas', 4)).toHaveLength(4);
  });
});

describe('las tintas', () => {
  it('dejan leer el título sobre cualquier portada', () => {
    for (let r = 0; r < 256; r += 51) {
      for (let g = 0; g < 256; g += 51) {
        for (let b = 0; b < 256; b += 51) {
          const t = tintasDe([r, g, b], [255 - r, g, b]);
          expect(contraste(rgb(t.fondo), rgb(t.titulo))).toBeGreaterThan(5);
          expect(contraste(rgb(t.segundo), rgb(t.enSegundo))).toBeGreaterThan(5);
        }
      }
    }
  });

  it('un libro sin portada tiene siempre la misma tela', () => {
    expect(tintasDeTela('Rayuela')).toEqual(tintasDeTela('Rayuela'));
  });

  it('salen de lo que más se ve en la portada', () => {
    const pixeles = [...Array(30).fill([20, 40, 160, 255]), ...Array(10).fill([230, 200, 30, 255])];
    expect(dominantes(pixeles.flat())).toEqual([
      [20, 40, 160],
      [230, 200, 30]
    ]);
    expect(dominantes([])).toBeNull();
  });
});

describe('el aspecto guardado', () => {
  it('va y vuelve, y ante algo que no conoce usa el de partida', () => {
    expect(leerAspecto(escribirAspecto({ madera: 'roble', decoracion: 'plantas' }))).toEqual({
      madera: 'roble',
      decoracion: 'plantas'
    });
    expect(leerAspecto('')).toEqual({ madera: 'nogal', decoracion: 'mixta' });
    expect(leerAspecto('x:y')).toEqual({ madera: 'nogal', decoracion: 'mixta' });
  });
});

describe('cabeElAutor', () => {
  const lomo = (ancho: number, encuadernacion: Lomo['encuadernacion'] = 'lisa'): Lomo => ({
    ancho,
    alto: 184,
    encuadernacion
  });

  it('cede el sitio al título, que manda', () => {
    expect(cabeElAutor('Sal y ceniza', lomo(38))).toBe(true);
    expect(cabeElAutor('Breve historia del viento', lomo(38))).toBe(false);
    expect(cabeElAutor('Breve historia del viento', lomo(60, 'nervios'))).toBe(false);
    expect(cabeElAutor('Breve historia', lomo(60))).toBe(true);
    expect(cabeElAutor('Sal', lomo(26))).toBe(false);
  });
});
