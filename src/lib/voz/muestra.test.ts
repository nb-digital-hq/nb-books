/** Oír una voz en Ajustes: suena una cada vez, y la que llega tarde ya no suena. */
import { beforeEach, describe, expect, it, vi } from 'vitest';

import type { EscuchaDeVoz, ProveedorDeVoz } from './contrato';
import { fraseDeMuestra, MuestraDeVoz } from './muestra.svelte';

const sonados: AudioFalso[] = [];
class AudioFalso {
  onended: (() => void) | null = null;
  pause = vi.fn();
  constructor(readonly fuente: string) {
    sonados.push(this);
  }
  play = async () => {};
}

const proveedor = () => {
  const p = { hablar: vi.fn(), parar: vi.fn() };
  return { p, voz: p as unknown as ProveedorDeVoz };
};

describe('la muestra de una voz', () => {
  beforeEach(() => {
    sonados.length = 0;
    vi.stubGlobal('Audio', AudioFalso);
    vi.stubGlobal(
      'fetch',
      vi.fn(async () => ({ ok: true, blob: async () => new Blob(['x']) }))
    );
    URL.createObjectURL = vi.fn(() => 'blob:x');
    URL.revokeObjectURL = vi.fn();
  });

  it('calla lo que estuviera leyendo, suena, y al acabar queda libre', async () => {
    const callar = vi.fn();
    const muestra = new MuestraDeVoz(callar);
    await muestra.alternar('elena', async () => '/elena.ogg');
    expect(callar).toHaveBeenCalledTimes(1);
    expect([muestra.suena, muestra.preparando]).toEqual(['elena', false]);
    sonados[0]?.onended?.();
    expect(muestra.suena).toBeNull();
    expect(URL.revokeObjectURL).toHaveBeenCalledTimes(1);
  });

  it('volver a tocar la misma la para', async () => {
    const muestra = new MuestraDeVoz();
    await muestra.alternar('elena', async () => '/elena.ogg');
    await muestra.alternar('elena', async () => '/elena.ogg');
    expect(muestra.suena).toBeNull();
    expect(sonados[0]?.pause).toHaveBeenCalled();
  });

  it('si se pide otra mientras una se prepara, solo suena la segunda', async () => {
    const muestra = new MuestraDeVoz();
    let lista = (_: string) => {};
    const lenta = muestra.tocar('lenta', () => new Promise((r) => (lista = r)));
    expect(muestra.preparando).toBe(true);
    await muestra.tocar('otra', async () => '/otra.ogg');
    lista('/lenta.ogg');
    await lenta;
    expect(sonados).toHaveLength(1);
    expect(muestra.suena).toBe('otra');
  });

  it('un fallo se dice y no deja el botón encendido', async () => {
    const muestra = new MuestraDeVoz();
    await expect(
      muestra.tocar('rota', async () => Promise.reject(new Error('no')))
    ).rejects.toThrow();
    expect([muestra.suena, muestra.preparando]).toEqual([null, false]);
  });

  it('la del sistema avisa cuando empieza de verdad, y pararla la calla', async () => {
    const { p, voz } = proveedor();
    const muestra = new MuestraDeVoz();
    void muestra.decir('es', voz, fraseDeMuestra('es-CO'));
    const [tramo, opciones, escucha] = p.hablar.mock.calls[0] as [
      { texto: string },
      { voz: string },
      EscuchaDeVoz
    ];
    expect(tramo.texto).toContain('libro nuevo');
    expect(opciones.voz).toBe('es');
    expect(muestra.preparando).toBe(true);
    (escucha.alAvanzar as (...a: unknown[]) => void)({});
    expect(muestra.preparando).toBe(false);
    muestra.parar();
    expect(p.parar).toHaveBeenCalled();
  });
});
