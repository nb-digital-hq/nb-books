import { describe, expect, it } from 'vitest';

import { CUANTAS_PRENDAS, CUANTOS_PEINADOS, DE_PARTIDA, leerEscenario, lookDe } from './aspecto';
import { ASIENTOS, ELENCO, SALAS } from './elenco';
import { Escena, encuadrar } from './escena';
import { enElGlobo, TOPE_DEL_GLOBO, trozosDe } from './globo';
import { PRENDAS } from './muneco';
import { Lupa, medidaPara } from './nitidez';
import { PEINADOS } from './peinados';
import { Pixeles } from './pixel';
import { bocaDe, duracionDe, gestoDe, type Momento, QUIETO_A } from './vida';

const FRASE =
  'La lámpara del faro llevaba tres noches encendida, y nadie en el pueblo sabía quién subía a darle cuerda; ni siquiera el farero, que dormía en la taberna y juraba, con la mano en el pecho, no haber pisado la escalera.';

const momento = (parte: Partial<Momento> = {}): Momento => ({
  t: 5,
  frase: FRASE,
  enFrase: 1,
  dura: 10,
  sonando: true,
  callado: 0,
  cuenta: 2,
  ...parte
});

describe('lo guardado', () => {
  it('ida y vuelta', () => {
    const e = {
      ...DE_PARTIDA,
      visible: true,
      quien: 'otto' as const,
      sala: 'cafe' as const,
      retoque: { peinado: 3, gafas: 0 },
      globo: false
    };
    expect(leerEscenario(JSON.stringify(e))).toEqual(e);
  });

  it('lo que no se entiende vuelve al de partida', () => {
    for (const roto of ['', '{', 'null', '[]', '7', '{"sala":"luna","quien":9,"retoque":"x"}'])
      expect(leerEscenario(roto)).toEqual(DE_PARTIDA);
    expect(leerEscenario('{"retoque":{"peinado":99,"gafas":-1,"piel":"red"}}').retoque).toEqual({});
  });

  it('sabe cuántos peinados y prendas hay', () => {
    expect(CUANTOS_PEINADOS).toBe(Object.keys(PEINADOS).length);
    expect(CUANTAS_PRENDAS).toBe(Object.keys(PRENDAS).length);
  });
});

describe('el globo', () => {
  it('parte la frase sin perder una palabra ni pasarse', () => {
    const trozos = trozosDe(FRASE);
    expect(trozos.length).toBeGreaterThan(1);
    expect(trozos.join(' ')).toBe(FRASE);
    for (const t of trozos) expect(t.length).toBeLessThanOrEqual(TOPE_DEL_GLOBO);
  });

  it('corta también lo que no tiene ni un espacio', () => {
    expect(trozosDe('a'.repeat(300)).join('')).toBe('a'.repeat(300));
    expect(trozosDe('   ')).toEqual([]);
  });

  it('avanza y termina con el último trozo entero', () => {
    let antes = -1;
    const trozos = trozosDe(FRASE);
    for (let a = 0; a <= 1; a += 0.05) {
      const g = enElGlobo(FRASE, a);
      const orden = trozos.indexOf(g.texto) * 1000 + g.vistas;
      expect(orden).toBeGreaterThanOrEqual(antes);
      antes = orden;
    }
    const fin = enElGlobo(FRASE, 1);
    expect(fin).toEqual({ texto: trozos.at(-1), vistas: trozos.at(-1)?.length });
    expect(enElGlobo('', 0.5)).toEqual({ texto: '', vistas: 0 });
  });
});

describe('lo que hace', () => {
  it('cierra la boca en las pausas y al acabar', () => {
    expect(bocaDe('a, a', 0.3)).toBe(0);
    expect(bocaDe('aaaa', 0.5)).toBeGreaterThan(0);
    expect(bocaDe('aaaa', 1)).toBe(0);
  });

  it('a más velocidad, menos tiempo', () => {
    expect(duracionDe(FRASE, 2)).toBeCloseTo(duracionDe(FRASE, 1) / 2);
  });

  it('en una pausa larga bebe, deja el vaso y al rato se duerme', () => {
    const en = (callado: number) => gestoDe(momento({ sonando: false, callado, t: callado }));
    expect(en(1).vaso).toBe('mesa');
    expect(en(4.8).vaso).toBe('mano');
    expect(en(9).vaso).toBe('mesa');
    expect(en(20).dormido).toBe(false);
    expect(en(QUIETO_A).dormido).toBe(true);
    // Desde ahí ya no se dibuja: tiene que haber quedado como estaba.
    expect(en(QUIETO_A + 1).pose).toEqual(en(QUIETO_A + 9).pose);
  });

  it('con movimiento reducido no se mueve', () => {
    expect(gestoDe(momento({ t: 1 }), true)).toEqual(
      gestoDe(momento({ t: 9, enFrase: 4, cuenta: 9 }), true)
    );
  });
});

describe('la escena', () => {
  globalThis.ImageData ??= class {
    data: Uint8ClampedArray;
    constructor(
      readonly width: number,
      readonly height: number
    ) {
      this.data = new Uint8ClampedArray(width * height * 4);
    }
  } as unknown as typeof ImageData;

  it('se pinta entera en todas las salas, asientos y tamaños', () => {
    for (const [w, h] of [
      [300, 170],
      [420, 900],
      [1500, 800]
    ] as const)
      for (const [i, sala] of SALAS.entries()) {
        const quien = Object.keys(ELENCO)[i] as keyof typeof ELENCO;
        const escena = new Escena(
          {
            look: lookDe({ quien, retoque: {} }),
            sala,
            asiento: ASIENTOS[i % ASIENTOS.length] ?? 'sillon',
            libro: ['#8c3038', '#e0bd72']
          },
          encuadrar(w, h).planta
        );
        const { data } = escena.pintar(gestoDe(momento()), 5, true).datos;
        let huecos = 0;
        for (let p = 3; p < data.length; p += 4) if (data[p] !== 255) huecos += 1;
        expect(huecos).toBe(0);
      }
  });

  it('nunca se ve a bloques: puntos enteros y, en grande, con más detalle', () => {
    for (const [w, h] of [
      [286, 214],
      [496, 612],
      [1128, 612],
      [1880, 1000],
      [2560, 1440],
      [3840, 2160],
      [1080, 2100]
    ] as const) {
      const { lado, planta, lupa } = encuadrar(w, h);
      expect(Number.isInteger(lado)).toBe(true);
      // Lo que mide cada punto de lo que se enseña, frente al alto de la pantalla.
      expect(lado / lupa.veces).toBeLessThanOrEqual(Math.max(2, h / 330));
      expect(planta.w * lado).toBeGreaterThanOrEqual(w);
      expect(planta.h * lado).toBeGreaterThanOrEqual(h);
      // Quien lee cabe entero y no se pierde en la sala.
      expect(planta.w).toBeGreaterThanOrEqual(78);
      expect(planta.h).toBeGreaterThanOrEqual(88);
    }
    expect(medidaPara(120, 90)).toEqual({ lado: 1, veces: 1 });
  });

  it('rehacer solo lo que cambia da lo mismo que hacerlo entero', () => {
    for (const [w, h] of [
      [1128, 612],
      [700, 640],
      [1080, 2100]
    ] as const) {
      const { planta, lupa } = encuadrar(w, h);
      const escena = new Escena(
        {
          look: lookDe({ quien: 'ines', retoque: {} }),
          sala: 'azotea',
          asiento: 'puf',
          libro: ['#8c3038', '#e0bd72']
        },
        planta
      );
      for (let i = 0; i < 12; i++) {
        const t = i * 0.9;
        const callado = Math.max(0, t - 5);
        const cuadro = escena.pintar(
          gestoDe(momento({ t, enFrase: t, sonando: !callado, callado })),
          t,
          !callado
        );
        lupa.ampliar(cuadro);
        const entera = new Lupa(planta.w, planta.h, lupa.veces);
        entera.ampliar(cuadro);
        const [a, b] = [lupa, entera].map((x) => Buffer.from(x.datos.data.buffer));
        expect(a?.equals(b as Buffer)).toBe(true);
      }
    }
  });

  it('sin cambios no rehace nada, y alisa los escalones sin inventar colores', () => {
    const p = new Pixeles(12, 12);
    p.v.fill(1);
    for (let j = 0; j < 12; j++) p.caja(0, j, j, 1, 2);
    const lupa = new Lupa(12, 12, 4);
    expect(lupa.ampliar(p)).toBe(true);
    expect(lupa.ampliar(p)).toBe(false);
    const v = new Uint32Array(lupa.datos.data.buffer);
    expect([...new Set(v)].sort()).toEqual([1, 2]);
    // Sin alisar, cada escalón mediría cuatro.
    let largo = 0;
    for (let j = 9; j < 40; j++) {
      const borde = (f: number) => v.subarray(f * 48, f * 48 + 48).lastIndexOf(2);
      largo = Math.max(largo, borde(j) - borde(j - 1));
    }
    expect(largo).toBeLessThan(4);
  });
});

describe('la esquina', () => {
  it('se guarda con su tamaño, y lo que no se reconoce vuelve al de partida', () => {
    const guardado = leerEscenario(
      '{"colocacion":"cuadro","esquina":"arriba-izquierda","tamano":"grande"}'
    );
    expect([guardado.colocacion, guardado.esquina, guardado.tamano]).toEqual([
      'cuadro',
      'arriba-izquierda',
      'grande'
    ]);
    const roto = leerEscenario('{"colocacion":"techo","esquina":"centro","tamano":7}');
    expect([roto.esquina, roto.tamano]).toEqual(['abajo-derecha', 'mediano']);
  });
});
