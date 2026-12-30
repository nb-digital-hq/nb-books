import { describe, expect, it } from 'vitest';
import { estirar } from './capaDeTexto';

describe('el texto sobre la imagen de una página', () => {
  const media = (t: string) => t.length * 0.5;

  it('ocupa justo el ancho de su renglón', () => {
    const pagina = { width: 420, height: 595 };
    const renglon = { text: 'x'.repeat(60), width: 0.7, height: 0.02 };
    const letra = renglon.height * pagina.height;
    const pintado = media(renglon.text) * letra * estirar(renglon, pagina, media);
    expect(pintado).toBeCloseTo(renglon.width * pagina.width, 5);
  });

  it('no estira lo que no se puede medir', () => {
    const pagina = { width: 420, height: 595 };
    expect(estirar({ text: '', width: 0.1, height: 0.02 }, pagina, media)).toBe(1);
    expect(estirar({ text: 'x', width: 0, height: 0.02 }, pagina, media)).toBe(1);
    expect(estirar({ text: 'x', width: 0.1, height: 0.02 }, null, media)).toBeGreaterThan(0);
  });
});
