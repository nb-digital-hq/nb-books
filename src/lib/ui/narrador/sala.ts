/**
 * Las salas donde se lee. Cada una se pinta una vez, a cualquier tamaño, y encima
 * va lo poco que se mueve: el fuego, la lluvia, una estrella.
 */
import { MATERIAL, SALA } from './colores';
import type { Sala } from './elenco';
import {
  BASE,
  BRILLO,
  CONTORNO,
  escala,
  HONDA,
  LUZ,
  mezclar,
  Pixeles,
  ruido,
  SOMBRA,
  type Tinta,
  tinta
} from './pixel';

export interface Planta {
  w: number;
  h: number;
  /** Dónde acaba la pared. */
  suelo: number;
  /** El centro, donde se sienta quien lee. */
  cx: number;
  /** Cuánto baja lo que cuelga: en una sala alta, el techo queda lejos. */
  cuelga: number;
}

const NEGRO = tinta('#07060c');

/** De arriba abajo, con las bandas entramadas como en el píxel de siempre. */
function degradado(
  p: Pixeles,
  x: number,
  y: number,
  w: number,
  h: number,
  colores: readonly string[]
) {
  const c = colores.map((x) => tinta(x));
  for (let j = 0; j < h; j++) {
    const t = (j / Math.max(1, h - 1)) * (c.length - 1);
    for (let i = 0; i < w; i++) {
      const trama = (((i & 1) * 2 + (j & 1) * 3) % 4) / 4 - 0.375;
      const k = Math.max(0, Math.min(c.length - 1, Math.round(t + trama)));
      p.punto(x + i, y + j, c[k] as Tinta);
    }
  }
}

/** Oscurece los bordes, para que lo de en medio mande. */
function penumbra(p: Pixeles, cx: number, cy: number, k: number) {
  const r = Math.hypot(Math.max(cx, p.w - cx), Math.max(cy, p.h - cy));
  for (let y = 0; y < p.h; y++) {
    for (let x = 0; x < p.w; x++) {
      const d = Math.hypot(x - cx, y - cy) / r;
      const paso = Math.floor(Math.max(0, d - 0.3) * 6 + ((x + y) & 1) * 0.5) / 6;
      if (paso > 0) p.punto(x, y, mezclar(p.en(x, y), NEGRO, Math.min(0.7, paso * k)));
    }
  }
}

/** Un halo de luz cálida. */
function halo(p: Pixeles, cx: number, cy: number, r: number, color: string, k: number) {
  const luz = tinta(color);
  for (let y = Math.max(0, cy - r); y < Math.min(p.h, cy + r); y++) {
    for (let x = Math.max(0, cx - r); x < Math.min(p.w, cx + r); x++) {
      const d = Math.hypot(x - cx, y - cy) / r;
      if (d >= 1) continue;
      const paso = Math.ceil((1 - d) * 4 - ((x + y) & 1) * 0.5) / 4;
      if (paso > 0) p.punto(x, y, mezclar(p.en(x, y), luz, paso * k));
    }
  }
}

/** Tablas a lo ancho, con sus juntas. */
function tarima(p: Pixeles, { w, h, suelo }: Planta, color: string) {
  const e = escala(color);
  p.caja(0, suelo, w, h - suelo, e[BASE]);
  let y = suelo;
  for (let n = 0; y < h; n++) {
    const alto = 3 + n;
    p.caja(0, y, w, 1, e[HONDA]);
    p.caja(0, y + 1, w, 1, e[LUZ]);
    for (let x = Math.floor(ruido(n, 2) * 30); x < w; x += 26 + Math.floor(ruido(x, n) * 22)) {
      p.caja(x, y + 1, 1, alto - 1, e[HONDA]);
    }
    for (let i = 0; i < w; i += 3)
      if (ruido(i, n, 4) > 0.72) p.caja(i, y + 2 + (i % Math.max(1, alto - 2)), 5, 1, e[SOMBRA]);
    y += alto;
  }
}

function alfombra(p: Pixeles, { cx, h, suelo }: Planta, color: string) {
  const [e, orla] = [escala(color), tinta(SALA.borde)];
  // En una sala alta sobra suelo, pero la alfombra sigue siendo la misma.
  const hondo = Math.min(26, h - suelo);
  const cy = suelo + hondo * 0.62;
  const [rx, ry] = [46, Math.max(6, hondo * 0.42)];
  p.bola(cx, cy + 1, rx + 1, ry, e[HONDA]);
  p.bola(cx, cy, rx, ry, (u, v) => {
    const d = u * u + v * v;
    if (d > 0.86) return e[SOMBRA];
    if (d > 0.7 && d < 0.78) return orla;
    return v < -0.2 ? e[LUZ] : e[BASE];
  });
}

/** Una estantería llena, de suelo a techo. */
function estanteria(p: Pixeles, x: number, y: number, w: number, h: number, semilla: number) {
  if (w < 8) return;
  const e = escala(SALA.nogal);
  p.caja(x, y, w, h, e[HONDA]);
  const lomos = SALA.lomos.map((c) => escala(c));
  for (let b = 0, j = y + 2; j + 13 <= y + h; b++, j += 15) {
    for (let i = x + 2; i < x + w - 3; ) {
      const s = ruido(i, b, semilla);
      const ancho = 2 + Math.floor(s * 3);
      const alto = 8 + Math.floor(ruido(i, b, semilla + 1) * 4);
      if (s < 0.93 && i + ancho <= x + w - 2) {
        const l = lomos[Math.floor(ruido(i, b, semilla + 2) * lomos.length)] as (typeof lomos)[0];
        p.caja(i, j + 12 - alto, ancho, alto, l[SOMBRA]);
        p.caja(i, j + 12 - alto, 1, alto, l[BASE]);
        if (ancho > 2) p.caja(i, j + 14 - alto, ancho, 1, l[LUZ]);
      }
      i += ancho;
    }
    p.caja(x, j + 12, w, 2, e[BASE]);
    p.caja(x, j + 12, w, 1, e[LUZ]);
  }
  for (const a of [x, x + w - 2]) p.caja(a, y, 2, h, e[BASE]);
}

/** El marco de una ventana y su cruz; lo de fuera lo pone quien llama. */
function marco(p: Pixeles, x: number, y: number, w: number, h: number, color: string) {
  const e = escala(color);
  p.caja(x - 3, y - 3, w + 6, 3, e[LUZ]);
  p.caja(x - 3, y, 3, h, e[BASE]);
  p.caja(x + w, y, 3, h, e[SOMBRA]);
  p.caja(x - 5, y + h, w + 10, 3, e[LUZ]);
  p.caja(x - 5, y + h + 2, w + 10, 1, e[HONDA]);
  p.caja(x + (w >> 1) - 1, y, 2, h, e[BASE]);
  p.caja(x, y + (h >> 1) - 1, w, 2, e[BASE]);
}

function lampara(p: Pixeles, x: number, base: number, alto: number) {
  const [l, luz] = [escala(MATERIAL.laton), escala(SALA.luzCalida)];
  p.caja(x, base - alto, 2, alto, l[SOMBRA]);
  p.caja(x - 5, base - 2, 12, 2, l[BASE]);
  for (let j = 0; j < 11; j++) {
    const a = 5 + Math.floor(j * 0.6);
    p.caja(x + 1 - a, base - alto - 6 + j, a * 2, 1, luz[j > 8 ? LUZ : BRILLO]);
    p.punto(x + a, base - alto - 6 + j, luz[SOMBRA]);
  }
}

const ventana = ({ cx, suelo }: Planta) => ({ x: cx - 25, y: 7, w: 50, h: suelo - 30 });
const chimenea = ({ cx, suelo }: Planta) => ({ x: cx - 92, y: suelo - 34, w: 36, h: 34 });
const cabeChimenea = (o: Planta) => o.cx - 92 > 2;

function pintarChimenea(p: Pixeles, o: Planta) {
  if (!cabeChimenea(o)) return;
  const { x, y, w, h } = chimenea(o);
  const e = escala(SALA.piedra);
  p.caja(x, 0, w, o.suelo, e[SOMBRA]);
  for (let j = 0; j < o.suelo; j += 5)
    for (let i = x - ((j / 5) % 2) * 4; i < x + w; i += 9) {
      const [a, b] = [Math.max(x, i), Math.min(x + w, i + 8)];
      p.caja(a, j, b - a, 4, e[ruido(i, j) > 0.5 ? BASE : SOMBRA]);
      p.caja(a, j, b - a, 1, e[LUZ]);
    }
  p.caja(x - 3, y - 4, w + 6, 4, escala(SALA.nogal)[LUZ]);
  p.caja(x + 6, y + 6, w - 12, h - 6, NEGRO);
  const [libro, jarron] = [escala(SALA.lomos[1]), escala(SALA.lomos[6])];
  p.caja(x + 3, y - 12, 4, 8, libro[BASE]);
  p.caja(x + 7, y - 10, 3, 6, libro[LUZ]);
  p.bola(x + w - 7, y - 8, 4, 4, jarron[BASE]);
}

const montes = (x: number, k: number) =>
  Math.sin(x * 0.045 + k) * 5 + Math.sin(x * 0.11 + k * 2) * 2.5;

function biblioteca(p: Pixeles, o: Planta) {
  const { w, suelo, cx } = o;
  const pared = escala(SALA.muroVerde);
  p.caja(0, 0, w, suelo, pared[SOMBRA]);
  for (let x = 0; x < w; x += 8) p.caja(x, 0, 1, suelo, pared[HONDA]);
  const v = ventana(o);
  degradado(p, v.x, v.y, v.w, v.h, SALA.noche);
  p.bola(v.x + 12, v.y + 11, 5.4, 5.4, tinta(SALA.luna));
  for (let i = 0; i < v.w; i++) {
    const alto = Math.round(9 + montes(i + 7, 1));
    p.caja(v.x + i, v.y + v.h - alto, 1, alto, tinta(SALA.ciudad[0]));
  }
  marco(p, v.x, v.y, v.w, v.h, SALA.nogal);
  estanteria(p, -3, 0, cx - 32, suelo, 3);
  estanteria(p, cx + 35, 0, w - cx - 32, suelo, 17);
  pintarChimenea(p, o);
  // El zócalo bajo la ventana.
  const z = escala(SALA.nogal);
  p.caja(cx - 35, suelo - 20, 70, 20, z[SOMBRA]);
  for (let x = cx - 33; x < cx + 32; x += 13) {
    p.caja(x, suelo - 17, 11, 14, z[BASE]);
    p.caja(x, suelo - 17, 11, 1, z[LUZ]);
  }
  tarima(p, o, SALA.nogal);
  alfombra(p, o, SALA.alfombra);
  penumbra(p, cx, suelo - 20, 0.75);
  halo(p, cx - 34, suelo - 44, 40, SALA.luzCalida, 0.34);
  lampara(p, cx - 36, suelo + 6, 42);
}

function estudio(p: Pixeles, o: Planta) {
  const { w, suelo, cx, cuelga } = o;
  const [muro, espuma] = [escala(SALA.muroEstudio), escala(SALA.espuma)];
  p.caja(0, 0, w, suelo, muro[BASE]);
  // Los paneles que apagan el eco: cuñas en damero, unas de pie y otras tumbadas.
  for (let j = 0, f = 0; j < suelo - 14; j += 16, f++)
    for (let i = (cx % 16) - 24, c = 0; i < w; i += 16, c++) {
      for (let k = 0; k < 15; k++) {
        const tono = [LUZ, BASE, SOMBRA, HONDA, SOMBRA][k % 5] as 1 | 2 | 3 | 4;
        if ((f + c) % 2) p.caja(i + k, j, 1, 15, espuma[tono]);
        else p.caja(i, j + k, 15, 1, espuma[tono]);
      }
    }
  p.caja(0, suelo - 14, w, 14, muro[HONDA]);
  p.caja(0, suelo - 14, w, 1, tinta(SALA.neonFrio));
  // El rótulo: un libro abierto en neón.
  const y = 9 + cuelga;
  p.caja(cx - 26, y - 5, 52, 22, muro[CONTORNO]);
  const [rosa, azul] = [tinta(SALA.neon), tinta(SALA.neonFrio)];
  for (const s of [-1, 1]) {
    p.linea(cx, y + 2, cx + s * 14, y - 1, rosa);
    p.linea(cx + s * 14, y - 1, cx + s * 14, y + 10, rosa);
    p.linea(cx + s * 14, y + 10, cx, y + 13, rosa);
    for (const k of [3, 6]) p.linea(cx + s * 3, y + k + 1, cx + s * 11, y + k - 1, azul);
    for (const k of [18, 21]) p.caja(cx + s * k, y + 3 + (k - 18), 1, 7 - (k - 18) * 2, azul);
  }
  p.linea(cx, y + 2, cx, y + 13, rosa);
  tarima(p, o, '#4d4a5e');
  alfombra(p, o, SALA.alfombraAzul);
  // Los monitores, en sus soportes.
  const caja = escala(MATERIAL.hierro);
  for (const x of [cx - 62, cx + 44]) {
    p.caja(x + 7, suelo - 20, 4, 24, caja[SOMBRA]);
    p.caja(x + 1, suelo + 3, 16, 2, caja[SOMBRA]);
    p.caja(x, suelo - 46, 18, 27, caja[SOMBRA]);
    p.caja(x + 1, suelo - 45, 16, 25, caja[HONDA]);
    p.bola(x + 9, suelo - 39, 3.4, 3.4, caja[LUZ]);
    p.bola(x + 9, suelo - 28, 6.4, 6.4, caja[BASE]);
    p.bola(x + 9, suelo - 28, 3.4, 3.4, caja[CONTORNO]);
  }
  penumbra(p, cx, suelo - 24, 0.55);
  halo(p, cx, y + 6, 40, SALA.neon, 0.24);
}

function cabana(p: Pixeles, o: Planta) {
  const { w, suelo, cx, cuelga } = o;
  const e = escala(SALA.pino);
  for (let j = -4, n = 0; j < suelo; j += 9, n++) {
    for (let k = 0; k < 9; k++) {
      const tono = [LUZ, LUZ, BASE, BASE, BASE, SOMBRA, SOMBRA, HONDA, CONTORNO][k] as 0;
      p.caja(0, j + k, w, 1, e[tono]);
    }
    for (let i = 0; i < w; i += 5)
      if (ruido(i, n) > 0.7) p.caja(i, j + 2 + (i % 4), 7, 1, e[SOMBRA]);
  }
  const v = ventana(o);
  degradado(p, v.x, v.y, v.w, v.h, SALA.lluvia);
  const pino = tinta(SALA.ciudad[1]);
  for (let i = 0; i < 6; i++) {
    const [x, alto] = [v.x + 3 + i * 9, 14 + Math.floor(ruido(i, 4) * 9)];
    for (let j = 0; j < alto; j++) {
      const a = Math.floor((j % 6) * 0.6 + j * 0.16);
      p.caja(Math.max(v.x, x - a), v.y + v.h - alto + j, Math.min(a * 2 + 1, v.w), 1, pino);
    }
  }
  marco(p, v.x, v.y, v.w, v.h, SALA.roble);
  // Cortinas a cuadros.
  const [rojo, claro] = [escala(SALA.alfombra), tinta(SALA.muroCrema)];
  for (const s of [0, 1])
    for (let j = 0; j < v.h + 2; j++) {
      const ancho = 11 - Math.floor(Math.sin((j / v.h) * Math.PI) * 5);
      for (let i = 0; i < ancho; i++) {
        const x = s ? v.x + v.w + 2 - i : v.x - 3 + i;
        const cuadro = (i >> 1) % 3 === 0 || (j >> 1) % 4 === 0;
        p.punto(x, v.y - 2 + j, cuadro ? mezclar(rojo[BASE], claro, 0.45) : rojo[BASE]);
      }
    }
  pintarChimenea(p, o);
  // Un cuadro y una repisa con tarros, si hay pared.
  if (w - cx > 70) {
    const r = escala(SALA.roble);
    p.caja(cx + 46, cuelga + 30, 34, 3, r[LUZ]);
    p.caja(cx + 46, cuelga + 32, 34, 1, r[HONDA]);
    SALA.lomos.slice(0, 4).forEach((c, i) => {
      const t = escala(c);
      p.caja(cx + 49 + i * 8, cuelga + 22, 5, 8, t[BASE]);
      p.caja(cx + 49 + i * 8, cuelga + 22, 1, 8, t[LUZ]);
      p.caja(cx + 49 + i * 8, cuelga + 20, 5, 2, r[SOMBRA]);
    });
  }
  tarima(p, o, SALA.roble);
  alfombra(p, o, SALA.alfombra);
  penumbra(p, cx, suelo - 20, 0.6);
  halo(p, cx + 36, suelo - 44, 38, SALA.luzCalida, 0.3);
  lampara(p, cx + 40, suelo + 4, 44);
}

function jardin(p: Pixeles, o: Planta) {
  const { w, h, suelo, cx, cuelga } = o;
  degradado(p, 0, 0, w, suelo, SALA.dia);
  const [oscuro, medio, claro] = SALA.verdes.map((c) => escala(c)) as [
    ReturnType<typeof escala>,
    ReturnType<typeof escala>,
    ReturnType<typeof escala>
  ];
  for (let x = 0; x < w; x++) {
    const lejos = Math.round(18 + montes(x, 2) * 1.4);
    p.caja(x, suelo - lejos, 1, lejos, mezclar(medio[BASE], tinta(SALA.dia[1]), 0.5));
    const cerca = Math.round(9 + montes(x * 1.4, 5));
    p.caja(x, suelo - cerca, 1, cerca, medio[SOMBRA]);
  }
  p.caja(0, suelo - 2, w, h - suelo + 2, medio[BASE]);
  for (let j = suelo - 2; j < h; j++)
    for (let i = 0; i < w; i++) {
      const s = ruido(i, j, 6);
      if (s > 0.86) p.punto(i, j, claro[BASE]);
      else if (s < 0.1) p.punto(i, j, medio[SOMBRA]);
    }
  SALA.flores.forEach((c, k) => {
    for (let n = 0; n < w / 22; n++) {
      const x = Math.floor(ruido(n, k, 31) * w);
      const y = suelo + 3 + Math.floor(ruido(n, k, 32) * (h - suelo - 5));
      if (Math.abs(x - cx) < 34) continue;
      p.caja(x - 1, y, 3, 1, tinta(c));
      p.caja(x, y - 1, 1, 3, tinta(c));
      p.punto(x, y, escala(MATERIAL.laton)[LUZ]);
    }
  });
  // El árbol: el tronco a un lado y la copa por encima de todo.
  const tronco = escala(SALA.nogal);
  const tx = cx - 40;
  for (let j = 16 + cuelga; j < suelo + 5; j++) {
    const a = 5 + Math.round(Math.max(0, j - suelo + 8) * 0.5);
    p.caja(tx - a, j, a * 2, 1, tronco[BASE]);
    p.caja(tx - a, j, 2, 1, tronco[LUZ]);
    p.caja(tx + a - 3, j, 3, 1, tronco[HONDA]);
    if (ruido(j, 8) > 0.6) p.caja(tx - 2, j, 3, 1, tronco[SOMBRA]);
  }
  for (let n = 0; n < 46; n++) {
    const x = tx + (ruido(n, 41) - 0.5) * 124;
    const y = cuelga + 4 + ruido(n, 42) * 20 - Math.abs(x - tx) * 0.06;
    const e = n < 18 ? oscuro : n < 34 ? medio : claro;
    p.bola(Math.round(x), Math.round(y), 9, 6, (u, v) =>
      v > 0.35 ? e[SOMBRA] : u + v < -0.7 ? e[LUZ] : e[BASE]
    );
  }
}

function azotea(p: Pixeles, o: Planta) {
  const { w, suelo, cx, cuelga } = o;
  degradado(p, 0, 0, w, suelo, [...SALA.noche, SALA.tarde[0], SALA.tarde[1]]);
  // Menguante: se pinta solo lo que no tapa la sombra.
  const luna = tinta(SALA.luna);
  for (let j = -8; j <= 8; j++)
    for (let i = -8; i <= 8; i++)
      if (i * i + j * j <= 66 && (i - 4) ** 2 + (j + 3) ** 2 > 46)
        p.punto(cx + 32 + i, cuelga + 17 + j, luna);
  const luz = tinta(SALA.ventanaEncendida);
  SALA.ciudad
    .slice()
    .reverse()
    .forEach((c, k) => {
      for (let x = -4, n = 0; x < w; n++) {
        const ancho = 10 + Math.floor(ruido(n, k, 51) * 12);
        const alto = 16 + Math.floor(ruido(n, k, 52) * 26) - k * 5;
        p.caja(x, suelo - alto, ancho - 1, alto, tinta(c));
        for (let j = suelo - alto + 3; j < suelo - 5; j += 4)
          for (let i = x + 2; i < x + ancho - 3; i += 3)
            if (ruido(i, j, 53) > 0.62) p.caja(i, j, 1, 2, k ? luz : mezclar(luz, tinta(c), 0.5));
        x += ancho;
      }
    });
  // La barandilla.
  const e = escala(MATERIAL.hierro);
  p.caja(0, suelo - 15, w, 2, e[LUZ]);
  for (let x = cx % 7; x < w; x += 7) p.caja(x, suelo - 13, 1, 13, e[BASE]);
  p.caja(0, suelo - 1, w, 2, e[SOMBRA]);
  tarima(p, o, SALA.roble);
  alfombra(p, o, SALA.alfombraAzul);
  // Macetas a los lados.
  for (const x of [cx - 58, cx + 52]) {
    const [m, v] = [escala(SALA.ladrillo), escala(SALA.verdes[1])];
    for (let n = 0; n < 9; n++)
      p.bola(x + (n % 3) * 4, suelo - 8 - Math.floor(n / 3) * 4, 4, 3, v[n % 2 ? BASE : SOMBRA]);
    p.caja(x - 1, suelo - 5, 11, 9, m[BASE]);
    p.caja(x - 2, suelo - 6, 13, 2, m[LUZ]);
  }
  penumbra(p, cx, suelo - 20, 0.4);
  // Una guirnalda de luces.
  const cable = tinta(SALA.ciudad[1]);
  for (let x = 0; x < w; x++) p.punto(x, cuelga + 6 + Math.round(guirnalda(x)), cable);
}
const guirnalda = (x: number) => 7 * Math.sin(((x % 60) / 60) * Math.PI);

function cafe(p: Pixeles, o: Planta) {
  const { w, suelo, cx, cuelga } = o;
  const [l, j0] = [escala(SALA.ladrillo), tinta(SALA.junta)];
  p.caja(0, 0, w, suelo, j0);
  for (let j = 0, f = 0; j < suelo; j += 5, f++)
    for (let i = (f % 2) * -5; i < w; i += 11) {
      const tono = ruido(i, j) > 0.75 ? LUZ : ruido(i, j) < 0.25 ? SOMBRA : BASE;
      p.caja(i, j, 10, 4, l[tono]);
    }
  // La pizarra, con su dibujo en tiza.
  const r = escala(SALA.roble);
  p.caja(cx - 28, cuelga + 6, 56, 31, r[BASE]);
  p.caja(cx - 28, cuelga + 6, 56, 1, r[LUZ]);
  p.caja(cx - 26, cuelga + 8, 52, 27, tinta('#26332d'));
  const tiza = tinta(SALA.muroCrema);
  for (const k of [0, 1, 2, 3]) p.caja(cx - 22, cuelga + 13 + k * 5, 15 + ((k * 7) % 9), 1, tiza);
  p.caja(cx + 7, cuelga + 18, 11, 7, tiza);
  p.caja(cx + 8, cuelga + 19, 9, 5, tinta('#26332d'));
  p.caja(cx + 18, cuelga + 19, 2, 4, tiza);
  p.caja(cx + 5, cuelga + 26, 15, 1, tiza);
  // Repisas con tazas y tarros.
  for (const s of [-1, 1])
    for (const y of [cuelga + 20, cuelga + 38]) {
      const x = s < 0 ? cx - 74 : cx + 36;
      p.caja(x, y, 38, 2, r[LUZ]);
      p.caja(x, y + 2, 38, 1, r[HONDA]);
      for (let n = 0; n < 5; n++) {
        const t = escala(SALA.lomos[(n * 3 + y) % SALA.lomos.length] as string);
        const alto = 5 + ((n * 5 + y) % 4);
        p.caja(x + 3 + n * 7, y - alto, 5, alto, t[BASE]);
        p.caja(x + 3 + n * 7, y - alto, 1, alto, t[LUZ]);
      }
    }
  const z = escala(SALA.nogal);
  p.caja(0, suelo - 13, w, 13, z[SOMBRA]);
  p.caja(0, suelo - 13, w, 1, z[LUZ]);
  for (let x = cx % 12; x < w; x += 12) p.caja(x, suelo - 12, 1, 12, z[HONDA]);
  tarima(p, o, SALA.nogal);
  alfombra(p, o, SALA.muroVerde);
  penumbra(p, cx, suelo - 22, 0.62);
  // Lámparas que cuelgan.
  for (const x of [cx - 46, cx + 46]) {
    halo(p, x, cuelga + 20, 32, SALA.luzCalida, 0.36);
    const e = escala(MATERIAL.hierro);
    p.caja(x, 0, 1, cuelga + 11, e[HONDA]);
    for (let k = 0; k < 5; k++) p.caja(x - 2 - k, cuelga + 11 + k, 5 + k * 2, 1, e[k ? BASE : LUZ]);
    p.caja(x - 3, cuelga + 16, 7, 2, escala(SALA.luzCalida)[BRILLO]);
  }
}

const PINTA: Record<Sala, (p: Pixeles, o: Planta) => void> = {
  biblioteca,
  estudio,
  cabana,
  jardin,
  azotea,
  cafe
};

export function pintarSala(sala: Sala, o: Planta): Pixeles {
  const p = new Pixeles(o.w, o.h);
  PINTA[sala](p, o);
  return p;
}

function fuego(p: Pixeles, o: Planta, t: number) {
  if (!cabeChimenea(o)) return;
  const { x, w } = chimenea(o);
  const n = Math.floor(t * 9);
  const [amarillo, naranja, rojo] = SALA.fuego.map((c) => tinta(c)) as [Tinta, Tinta, Tinta];
  const base = o.suelo - 3;
  for (let i = 0; i < w - 18; i++) {
    const medio = 1 - Math.abs(i - (w - 18) / 2) / ((w - 18) / 2);
    const alto = Math.round(4 + medio * 12 * (0.6 + ruido(i >> 1, n) * 0.5));
    p.caja(x + 9 + i, base - alto, 1, alto, rojo);
    p.caja(x + 9 + i, base - Math.round(alto * 0.7), 1, Math.round(alto * 0.7), naranja);
    p.caja(x + 9 + i, base - Math.round(alto * 0.35), 1, Math.round(alto * 0.35), amarillo);
  }
  p.caja(x + 8, base, w - 16, 3, escala(SALA.nogal)[SOMBRA]);
}

/** Lo que se mueve, encima de la sala ya pintada. */
export function animarSala(p: Pixeles, sala: Sala, o: Planta, t: number, sonando: boolean) {
  const { w, suelo, cx, cuelga } = o;
  switch (sala) {
    case 'biblioteca':
      titilar(p, ventana(o), t);
      return fuego(p, o, t);
    case 'cabana':
      llover(p, ventana(o), t);
      return fuego(p, o, t);
    case 'azotea': {
      titilar(p, { x: 0, y: 0, w, h: suelo - 46 }, t);
      for (let x = 6; x < w; x += 12) {
        const encendida = ruido(x, Math.floor(t * 1.5)) > 0.12;
        const c = escala(SALA.luzCalida)[encendida ? BRILLO : SOMBRA];
        p.caja(x, cuelga + 7 + Math.round(guirnalda(x)), 2, 3, c);
      }
      return;
    }
    case 'jardin': {
      const nube = tinta(SALA.nube);
      for (let n = 0; n < 3; n++) {
        const x = Math.round(((n * 83 + t * (1.2 + n * 0.4)) % (w + 50)) - 25);
        for (const [dx, dy, r] of [
          [0, 0, 6],
          [7, -2, 7],
          [15, 0, 5]
        ] as const)
          for (let j = -3; j <= 2; j++)
            for (let i = -r; i <= r; i++) {
              const [a, b] = [x + dx + i, cuelga + 34 + n * 7 + dy + j];
              // Por detrás del árbol y de quien lee: solo sobre el cielo.
              if (i * i + j * j * 5 <= r * r && esCielo(p.en(a, b))) p.punto(a, b, nube);
            }
      }
      const ala = Math.floor(t * 7) % 2;
      const [mx, my] = [cx + 46 + Math.sin(t * 0.8) * 13, suelo - 22 + Math.sin(t * 1.7) * 7];
      p.caja(Math.round(mx) - 3 + ala, Math.round(my), 3 - ala, 3, tinta(SALA.flores[0]));
      p.caja(Math.round(mx) + 1, Math.round(my), 3 - ala, 3, tinta(SALA.flores[0]));
      p.caja(Math.round(mx), Math.round(my), 1, 3, NEGRO);
      return;
    }
    case 'estudio': {
      // El vúmetro sigue la voz; callada, se queda abajo.
      const n = Math.floor(t * 10);
      for (let i = 0; i < 12; i++) {
        const nivel = sonando ? 1 + Math.floor(ruido(i, n) * 6) : 1;
        for (let j = 0; j < nivel; j++)
          p.caja(
            cx - 24 + i * 4,
            suelo - 3 - j * 2,
            3,
            1,
            tinta(j > 4 ? SALA.neon : SALA.neonFrio)
          );
      }
      return;
    }
    default:
  }
}

const cielos = new Set(SALA.dia.map((c) => tinta(c)));
const esCielo = (c: Tinta) => cielos.has(c);

function titilar(p: Pixeles, v: { x: number; y: number; w: number; h: number }, t: number) {
  const [clara, tenue] = [tinta(SALA.estrella), tinta(SALA.ciudad[1])];
  for (let n = 0; n < (v.w * v.h) / 130; n++) {
    const x = v.x + Math.floor(ruido(n, 61) * v.w);
    const y = v.y + Math.floor(ruido(n, 62) * v.h * 0.7);
    // La cruz de la ventana va por delante.
    const enCruz = Math.abs(x - v.x - v.w / 2) <= 1 || Math.abs(y - v.y - v.h / 2) <= 1;
    if (!enCruz) p.punto(x, y, ruido(n, Math.floor(t * 1.3 + n)) > 0.25 ? clara : tenue);
  }
}

function llover(p: Pixeles, v: { x: number; y: number; w: number; h: number }, t: number) {
  const gota = tinta(MATERIAL.agua);
  for (let n = 0; n < 26; n++) {
    const x = v.x + 8 + Math.floor(ruido(n, 71) * (v.w - 16));
    const y = v.y + Math.floor((ruido(n, 72) * v.h + t * (38 + ruido(n, 73) * 20)) % (v.h - 3));
    if (Math.abs(x - v.x - v.w / 2) > 1 && Math.abs(y - v.y - v.h / 2) > 3)
      p.caja(x, y, 1, 3, mezclar(p.en(x, y), gota, 0.55));
  }
}
