/**
 * La voz del sistema en Linux: pausar y seguir. El sintetizador no sabe quedarse a medias,
 * así que seguir es repetir la frase; antes no se repetía y la lectura se quedaba muda con
 * el botón diciendo que hablaba.
 */
import { beforeEach, describe, expect, it, vi } from 'vitest';

const ipc = vi.hoisted(() => ({
  voiceSpeak: vi.fn(async () => {}),
  voiceStop: vi.fn(async () => {}),
  voiceStatus: vi.fn(async () => ({ available: true, reason: null, voices: [] })),
  onDomainEvent: vi.fn(async () => () => {})
}));
vi.mock('$core/ipc', () => ipc);

import { VozDelRuntime } from './runtime';

const tramo = {
  bloque: 3,
  texto: 'El faro llevaba diez años apagado.',
  locator: { version: 1, href: 'a', mediaType: '', title: null, locations: {}, text: null }
};
const escucha = { alAvanzar: vi.fn(), alTerminarTramo: vi.fn(), alFallar: vi.fn() };

describe('la voz del runtime', () => {
  beforeEach(() => vi.clearAllMocks());

  it('al seguir después de una pausa, vuelve a decir la frase con la misma voz', () => {
    const voz = new VozDelRuntime();
    voz.hablar(tramo, { voz: 'elena', velocidad: 1.25 }, escucha);
    voz.pausar();
    expect(ipc.voiceStop).toHaveBeenCalledTimes(1);
    voz.reanudar();
    expect(ipc.voiceSpeak).toHaveBeenCalledTimes(2);
    expect(ipc.voiceSpeak).toHaveBeenLastCalledWith(3, tramo.texto, 1.25, 'elena');
  });

  it('parada del todo, seguir no dice nada', () => {
    const voz = new VozDelRuntime();
    voz.hablar(tramo, { voz: null, velocidad: 1 }, escucha);
    voz.pausar();
    voz.parar();
    voz.reanudar();
    expect(ipc.voiceSpeak).toHaveBeenCalledTimes(1);
  });
});
