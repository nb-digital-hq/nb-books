/** Junta la sala, el asiento, a quien lee, su libro y su vaso en un fotograma. */
import { delante, detras } from './asiento';
import { MATERIAL, SALA } from './colores';
import type { Asiento, Sala } from './elenco';
import { ALTO, ANCHO, type Look, Muneco, type Partes, PIE } from './muneco';
import { Lupa, medidaPara } from './nitidez';
import { BASE, type Escala, escala, HONDA, LUZ, Pixeles, SOMBRA, tinta } from './pixel';
import { animarSala, type Planta, pintarSala } from './sala';
import type { Gesto } from './vida';

/** La escena que cabe en tantos puntos: los que sobran por arriba son pared, y algo, suelo. */
export function plantaPara(w: number, h: number): Planta {
  const suelo = Math.round(h - 22 - Math.max(0, h - 130) * 0.2);
  return {
    w,
    h,
    suelo,
    cx: Math.round(w / 2),
    cuelga: Math.max(0, Math.round((suelo - 78) * 0.55))
  };
}

/** Lo que hay que pintar en un hueco, en píxeles de pantalla, para que se vea nítido. */
export function encuadrar(ancho: number, alto: number) {
  const { lado, veces } = medidaPara(ancho, alto);
  // Hasta el borde: lo que no llega a un punto entero se recorta, no se estira.
  const planta = plantaPara(Math.ceil(ancho / lado), Math.ceil(alto / lado));
  return { lado, planta, lupa: new Lupa(planta.w, planta.h, veces) };
}

/** Dónde queda, de abajo arriba y en tanto por uno, lo alto de la cabeza. */
export const sobreLaCabeza = (o: Planta): number => (o.h - o.suelo + 49) / o.h;

export interface Quienes {
  look: Look;
  sala: Sala;
  asiento: Asiento;
  /** Los dos colores del libro, como en su lomo. */
  libro: readonly [string, string];
}

export class Escena {
  readonly cuadro: Pixeles;
  readonly #fondo: Pixeles;
  readonly #persona = new Pixeles(ANCHO, ALTO);
  readonly #m: Muneco;
  readonly #tapa: Escala;
  readonly #dibujo: Escala;

  constructor(
    readonly q: Quienes,
    readonly planta: Planta
  ) {
    this.cuadro = new Pixeles(planta.w, planta.h);
    this.#fondo = pintarSala(q.sala, planta);
    this.#m = new Muneco(q.look);
    this.#tapa = escala(q.libro[0]);
    this.#dibujo = escala(q.libro[1]);
  }

  pintar(g: Gesto, t: number, sonando: boolean): Pixeles {
    const { cuadro, planta, q } = this;
    cuadro.v.set(this.#fondo.v);
    animarSala(cuadro, q.sala, planta, t, sonando);
    const [x, y] = [planta.cx, planta.suelo + 15];
    // La sombra en el suelo.
    detras(cuadro, q.asiento, x, y);
    this.#mesa(x + 32, y);
    const p = this.#persona;
    p.limpiar();
    const partes = this.#m.frente(p, g.pose, (lienzo, d) => this.#libro(lienzo, d, g));
    if (g.vaso === 'mano') {
      const [mx, my] = g.pose.manos[1];
      this.#vaso(p, Math.round(partes.hombros[0] + mx) - 2, Math.round(partes.hombros[1] + my) - 6);
    }
    p.contornear();
    cuadro.pegar(p, x - PIE[0], y - PIE[1]);
    if (g.vaso === 'mesa') this.#vaso(cuadro, x + 27, y - 24);
    delante(cuadro, q.asiento, x, y);
    if (q.sala === 'estudio') this.#micro(x, y);
    if (g.dormido) this.#zetas(x + 14, y - 58, t);
    return cuadro;
  }

  /** El libro abierto, visto por las tapas. */
  #libro(p: Pixeles, d: Partes, g: Gesto) {
    const x = d.hombros[0];
    const y = d.hombros[1] + 8 + Math.round(g.baja * 3);
    const [tapa, hoja] = [this.#tapa, escala(MATERIAL.hoja)];
    for (let i = -14; i < 14; i++) {
      const lejos = i < 0 ? -i : i + 1;
      const sube = Math.round(2 - lejos / 7);
      p.caja(x + i, y + sube - 2, 1, 2, hoja[lejos % 3 ? LUZ : SOMBRA]);
      const tono = lejos < 3 ? SOMBRA : i < -9 ? LUZ : BASE;
      p.caja(x + i, y + sube, 1, 13, tapa[tono]);
      p.punto(x + i, y + sube + 12, tapa[HONDA]);
    }
    p.caja(x - 1, y + 1, 2, 14, tapa[HONDA]);
    for (const s of [-10, 4]) {
      p.caja(x + s, y + 4, 6, 1, this.#dibujo[BASE]);
      p.caja(x + s, y + 9, 6, 1, this.#dibujo[BASE]);
      p.caja(x + s + 2, y + 6, 2, 2, this.#dibujo[LUZ]);
    }
    if (g.hoja === null) return;
    // La página que pasa se levanta y cae al otro lado.
    const punta = Math.round(Math.cos(g.hoja * Math.PI) * 12);
    const alto = Math.round(Math.sin(g.hoja * Math.PI) * 9);
    const n = Math.max(1, Math.abs(punta));
    for (let k = 0; k <= n; k++) {
      const px = x + Math.sign(punta) * k;
      const sube = Math.round((alto * k) / n);
      p.caja(px, y - 1 - sube, 1, sube + 2, hoja[k === n ? SOMBRA : LUZ]);
    }
  }

  #mesa(x: number, y: number) {
    const e = escala(SALA.roble);
    const p = this.cuadro;
    p.caja(x - 1, y - 14, 3, 15, e[SOMBRA]);
    p.caja(x - 5, y, 11, 2, e[HONDA]);
    p.bola(x, y - 15, 10, 3, e[HONDA]);
    p.bola(x, y - 16, 10, 3, e[LUZ]);
  }

  #vaso(p: Pixeles, x: number, y: number) {
    const [vidrio, agua] = [tinta(MATERIAL.vaso), tinta(MATERIAL.agua)];
    p.caja(x, y, 5, 8, vidrio);
    p.caja(x + 1, y + 3, 3, 4, agua);
    p.caja(x + 1, y + 3, 3, 1, escala(MATERIAL.agua)[LUZ]);
    p.punto(x + 1, y + 1, tinta(MATERIAL.diente));
  }

  /** El micrófono en su brazo, que no tapa ni la cara ni el libro. */
  #micro(x: number, y: number) {
    const e = escala(MATERIAL.metal);
    const p = this.cuadro;
    p.linea(x - 46, y - 8, x - 40, y - 48, e[SOMBRA], 2);
    p.linea(x - 40, y - 48, x - 21, y - 36, e[SOMBRA], 2);
    p.bola(x - 40, y - 48, 2, 2, e[LUZ]);
    p.caja(x - 22, y - 40, 7, 10, e[HONDA]);
    p.caja(x - 21, y - 39, 5, 8, e[BASE]);
    for (const j of [0, 2, 4]) p.caja(x - 21, y - 38 + j, 5, 1, e[LUZ]);
  }

  #zetas(x: number, y: number, t: number) {
    const c = tinta(SALA.estrella);
    for (let n = 0; n < 3; n++) {
      const [zx, zy, w] = [x + n * 6, y - n * 7 - (Math.floor(t * 1.5) % 2), 3 + n];
      zeta(this.cuadro, zx, zy, w, c);
    }
  }
}

function zeta(p: Pixeles, x: number, y: number, w: number, c: number) {
  p.caja(x, y, w, 1, c);
  p.linea(x + w - 1, y, x, y + w - 1, c);
  p.caja(x, y + w - 1, w, 1, c);
}
