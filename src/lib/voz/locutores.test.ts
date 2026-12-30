/** Los locutores vistos desde la interfaz: que se ofrezcan solo los que se pueden usar. */

import { beforeEach, describe, expect, it, vi } from 'vitest';

const vista = vi.hoisted(() => vi.fn());
vi.mock('$core/ipc', () => ({ synthesizeNeuralSpeech: vi.fn(), rutaDeImagen: (r: string) => r }));
vi.mock('$core/ipc/voz', () => ({ announcers: vista }));

const { leerEstilo, VozDeLocutores } = await import('./locutores');

const voz = (id: string, language: string, installed: boolean) => ({
  id,
  name: id,
  language,
  installed
});

beforeEach(() => {
  vista.mockReset();
});

describe('los locutores', () => {
  it('solo ofrecen los instalados y no salen a la red', async () => {
    vista.mockResolvedValue({
      supported: true,
      voices: [voz('a', 'es-ES', false), voz('b', 'es-MX', true)]
    });
    const locutores = new VozDeLocutores();
    const declaracion = await locutores.preparar();
    expect(declaracion).toMatchObject({ disponible: true, necesitaRed: false });
    expect(locutores.voces()).toEqual([{ id: 'b', nombre: 'b', idioma: 'es-MX' }]);
  });

  it('sin ninguno descargado dicen que falta descargar, y sin motor que aquí no se puede', async () => {
    const locutores = new VozDeLocutores();
    vista.mockResolvedValue({ supported: true, voices: [voz('a', 'es-ES', false)] });
    expect((await locutores.preparar()).motivo).toBe('sin-locutores');
    vista.mockResolvedValue({ supported: false, voices: [voz('a', 'es-ES', true)] });
    expect(await locutores.preparar()).toMatchObject({
      disponible: false,
      motivo: 'sin-recursos'
    });
  });

  it('no se declaran disponibles si el runtime no contesta', async () => {
    vista.mockRejectedValue(new Error('el puente no responde'));
    expect((await new VozDeLocutores().preparar()).disponible).toBe(false);
  });

  it('un estilo que no se entiende es el de fábrica', () => {
    expect(leerEstilo('')).toEqual({ expresion: 'natural', pausas: 'normales', tono: 0 });
    expect(leerEstilo('{"tono":2}')).toEqual({ expresion: 'natural', pausas: 'normales', tono: 2 });
  });
});
