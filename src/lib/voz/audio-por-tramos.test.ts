import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import { AudioPorTramos } from './audio-por-tramos';
import { componer, cortes, leerOpus, msDe, muestrasDe } from './ogg';

const PREVIAS = 312;

function unir(partes: Uint8Array[]): Uint8Array {
  const b = new Uint8Array(partes.reduce((s, p) => s + p.length, 0));
  let o = 0;
  for (const p of partes) {
    b.set(p, o);
    o += p.length;
  }
  return b;
}

/** Un Ogg Opus inventado: paquetes de 20 ms, con «silencio» donde se pida. */
function libro(segundos: number, callado: (s: number) => boolean = () => false): Uint8Array {
  const n = segundos * 50;
  const paquetes = Array.from({ length: n }, (_, i) => {
    const p = new Uint8Array(callado(i / 50) ? 3 : 60 + (i % 7) * 40).fill(i & 255);
    p[0] = 0x08; // SILK de 20 ms, un cuadro.
    return p;
  });
  const cabeza = new Uint8Array(19);
  cabeza.set(new TextEncoder().encode('OpusHead'));
  cabeza.set([1, 1, PREVIAS & 255, PREVIAS >> 8], 8);
  const datos = unir(paquetes);
  let o = 0;
  const desde = paquetes.map((p) => {
    o += p.length;
    return o - p.length;
  });
  return unir(
    componer(
      {
        datos,
        cabeza,
        etiquetas: new TextEncoder().encode('OpusTags'),
        desde: Int32Array.from(desde),
        largo: Int32Array.from(paquetes.map((p) => p.length)),
        muestra: Float64Array.from(paquetes, (_, i) => i * 960),
        paquetes: n,
        total: n * 960,
        previas: PREVIAS
      },
      0,
      n
    )
  );
}

/** Lo mismo, pero sin admitir que falte. */
function hay<T>(x: T | null | undefined): T {
  if (x === null || x === undefined) throw new Error('falta');
  return x;
}

describe('partir un Ogg Opus', () => {
  it('sabe lo que dura un paquete por su primer byte', () => {
    expect(muestrasDe(0x08, 0)).toBe(960);
    expect(muestrasDe(0xf8, 0)).toBe(960);
    expect(muestrasDe(0xf9, 0)).toBe(1920);
    expect(muestrasDe(0xfb, 3)).toBe(2880);
  });

  it('lee lo que escribe, y rechaza lo que no es Opus o está cortado', () => {
    const b = libro(10);
    const o = hay(leerOpus(b));
    expect(o.paquetes).toBe(500);
    expect(o.previas).toBe(PREVIAS);
    expect(msDe(o, 500)).toBeCloseTo(10_000 - PREVIAS / 48, 3);
    expect(leerOpus(b.slice(0, b.length - 9))).toBeNull();
    expect(leerOpus(new Uint8Array(4000))).toBeNull();
  });

  it('corta en el silencio más cercano al final del tramo', () => {
    const o = hay(leerOpus(libro(700, (s) => (s >= 290 && s < 291) || (s >= 585 && s < 586))));
    const puntos = cortes(o).map((p) => msDe(o, p) / 1000);
    expect(puntos).toHaveLength(3);
    expect(puntos[1]).toBeGreaterThan(290);
    expect(puntos[1]).toBeLessThan(291);
    expect(puntos[2]).toBeGreaterThan(585);
    expect(puntos[2]).toBeLessThan(586);
  });

  it('los tramos juntos tienen todos los paquetes, ni uno más ni uno menos', () => {
    const o = hay(leerOpus(libro(700)));
    const puntos = [...cortes(o), o.paquetes];
    const largos: number[] = [];
    for (let i = 0; i + 1 < puntos.length; i++) {
      const t = hay(leerOpus(unir(componer(o, hay(puntos[i]), hay(puntos[i + 1])))));
      expect(t.previas).toBe(i === 0 ? PREVIAS : 0);
      largos.push(...t.largo);
    }
    expect(largos).toEqual([...o.largo]);
  });
});

describe('un audio por tramos se maneja como uno solo', () => {
  class Doble {
    static todos: Doble[] = [];
    currentTime = 0;
    readyState = 1;
    ended = false;
    error = null;
    sonando = false;
    src = '';
    playbackRate = 1;
    ontimeupdate: (() => void) | null = null;
    onended: (() => void) | null = null;
    onpause: (() => void) | null = null;
    onerror: (() => void) | null = null;
    constructor() {
      Doble.todos.push(this);
    }
    play() {
      this.sonando = true;
      return Promise.resolve();
    }
    pause() {
      this.sonando = false;
      this.onpause?.();
    }
    addEventListener() {}
    removeAttribute() {
      this.src = '';
    }
  }
  const sonando = () => Doble.todos.filter((d) => d.sonando);

  beforeEach(() => {
    Doble.todos = [];
    vi.stubGlobal('Audio', Doble);
    let n = 0;
    vi.spyOn(URL, 'createObjectURL').mockImplementation(() => `blob:${n++}`);
    vi.spyOn(URL, 'revokeObjectURL').mockImplementation(() => {});
  });
  afterEach(() => {
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
  });

  it('salta a otro tramo sin pararse, y la posición es la del libro', async () => {
    const a = hay(AudioPorTramos.desde(libro(900)));
    const pausas = vi.fn();
    a.onpause = pausas;
    a.playbackRate = 1.5;
    await a.play();
    a.currentTime = 640;
    expect(a.currentTime).toBeCloseTo(640, 3);
    expect(sonando()).toHaveLength(1);
    expect(hay(sonando()[0]).currentTime).toBeLessThan(60);
    expect(hay(sonando()[0]).playbackRate).toBe(1.5);
    a.currentTime = 12;
    expect(hay(sonando()[0]).currentTime).toBeCloseTo(12, 3);
    expect(pausas).not.toHaveBeenCalled();
  });

  it('al acabar un tramo sigue el siguiente, y solo el último termina', async () => {
    const a = hay(AudioPorTramos.desde(libro(620)));
    const fin = vi.fn();
    a.onended = fin;
    await a.play();
    for (let i = 0; i < 20 && fin.mock.calls.length === 0; i++) {
      const d = hay(sonando()[0]);
      d.ended = true;
      d.onended?.();
      if (fin.mock.calls.length === 0) expect(sonando().filter((x) => x !== d)).toHaveLength(1);
    }
    expect(fin).toHaveBeenCalledOnce();
    expect(a.paused).toBe(true);
  });

  it('soltarlo revoca todas las direcciones', () => {
    const a = hay(AudioPorTramos.desde(libro(620)));
    a.currentTime = 500;
    a.src = '';
    expect(URL.revokeObjectURL).toHaveBeenCalledTimes(
      vi.mocked(URL.createObjectURL).mock.calls.length
    );
  });
});
