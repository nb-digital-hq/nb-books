import { describe, expect, it } from 'vitest';
import { parrafoDe, seLee } from './anclaje';

describe('a qué párrafo se vuelve', () => {
  const comun = 'Nadie en el pueblo recordaba quién había plantado el primer almendro de la plaza.';
  const libro = [
    'Capítulo 1',
    `Mateo miró a Clara. ${comun}`,
    `${comun} El faro llevaba diez años apagado.`,
    `${comun} Mateo miró a Clara. La lluvia llevaba tres días cayendo.`,
    `${comun} El reloj de la estación marcaba las cuatro.`
  ];

  it('es el mismo que se apuntó aunque otros empiecen igual', () => {
    const total = libro.join('').length;
    let desde = 0;
    for (const [i, texto] of libro.entries()) {
      expect(parrafoDe(libro, texto, desde / total)).toBe(i);
      desde += texto.length;
    }
  });

  it('con una frase de dentro, el párrafo que la tiene y no el que empieza por ella', () => {
    expect(parrafoDe(libro, 'Mateo miró a Clara.', 0.6)).toBe(3);
    expect(parrafoDe(libro, 'Mateo miró a Clara.', 0.02)).toBe(1);
  });

  it('mide la cercanía en letras y no en párrafos', () => {
    // Un párrafo larguísimo y luego un diálogo de réplicas repetidas.
    const dialogo = ['x '.repeat(4000), '—Sí, claro.', '—No.', '—Sí, claro.', 'Fin. '.repeat(400)];
    const total = dialogo.join('').length;
    expect(parrafoDe(dialogo, '—Sí, claro.', 8000 / total)).toBe(1);
  });

  it('acepta un comienzo parecido solo si la cita ya no está', () => {
    expect(parrafoDe(libro, `${comun} Esto se corrigió en otra edición.`, 0.9)).toBe(4);
    expect(parrafoDe(libro, 'No está en ninguna parte de este libro.', 0.5)).toBe(-1);
    expect(parrafoDe(libro, 'ab', 0.5)).toBe(-1);
  });
});

describe('qué párrafo se está leyendo', () => {
  it('no cuenta la última línea del anterior asomando arriba', () => {
    expect(seLee({ top: -80, bottom: 12 }, 0, 600)).toBe(false);
    expect(seLee({ top: -12, bottom: 12 }, 0, 600)).toBe(false);
    expect(seLee({ top: 12, bottom: 100 }, 0, 600)).toBe(true);
    expect(seLee({ top: 0, bottom: 14 }, 0, 600)).toBe(true);
  });

  it('cuenta el párrafo largo que llena la pantalla', () => {
    expect(seLee({ top: -900, bottom: 900 }, 0, 600)).toBe(true);
    expect(seLee({ top: 601, bottom: 900 }, 0, 600)).toBe(false);
  });
});
