/** Dónde se sienta quien lee: lo que queda detrás y lo que tapa por delante. */
import { ASIENTO, MATERIAL, SALA } from './colores';
import type { Asiento } from './elenco';
import { BASE, BRILLO, escala, HONDA, LUZ, type Pixeles, SOMBRA } from './pixel';

/** Una caja mullida, con sus esquinas redondas, luz arriba y sombra abajo. */
function mullido(p: Pixeles, x: number, y: number, w: number, h: number, color: string, r = 2) {
  const e = escala(color);
  for (let j = 0; j < h; j++) {
    const m = j < r ? r - j : j >= h - r ? r - (h - 1 - j) : 0;
    p.caja(x + m, y + j, w - m * 2, 1, e[j < 2 ? LUZ : j > h - 4 ? SOMBRA : BASE]);
    p.punto(x + m, y + j, e[LUZ]);
    p.punto(x + w - 1 - m, y + j, e[HONDA]);
  }
}

/** `x`, el centro; `y`, dónde pisan los pies. */
export function detras(p: Pixeles, asiento: Asiento, x: number, y: number) {
  const cadera = y - 13;
  switch (asiento) {
    case 'sillon': {
      mullido(p, x - 20, cadera - 40, 40, 50, ASIENTO.sillon, 7);
      const e = escala(ASIENTO.sillon);
      // El capitoné.
      for (let j = 0; j < 4; j++)
        for (let i = 0; i < 4; i++)
          p.caja(x - 13 + i * 8 + (j % 2) * 3, cadera - 33 + j * 8, 2, 2, e[HONDA]);
      mullido(p, x - 24, cadera - 30, 7, 26, ASIENTO.sillon, 3);
      mullido(p, x + 17, cadera - 30, 7, 26, ASIENTO.sillon, 3);
      return;
    }
    case 'sofa':
      mullido(p, x - 48, cadera - 24, 96, 34, ASIENTO.sofa, 4);
      p.caja(x - 1, cadera - 22, 1, 24, escala(ASIENTO.sofa)[HONDA]);
      mullido(p, x - 42, cadera - 14, 17, 14, ASIENTO.puf, 3);
      return;
    case 'mecedora': {
      const e = escala(ASIENTO.mecedora);
      for (const i of [-17, -9, -1, 7, 15]) {
        p.caja(x + i, cadera - 38, 3, 42, e[BASE]);
        p.caja(x + i, cadera - 38, 1, 42, e[LUZ]);
        p.caja(x + i + 2, cadera - 38, 1, 42, e[HONDA]);
      }
      mullido(p, x - 20, cadera - 43, 41, 8, ASIENTO.mecedora, 3);
      p.caja(x - 19, cadera - 20, 39, 2, e[SOMBRA]);
      mullido(p, x - 14, cadera - 28, 28, 28, ASIENTO.rayado, 3);
      return;
    }
    case 'estudio': {
      const hierro = escala(MATERIAL.hierro);
      p.caja(x - 2, cadera + 6, 4, 9, hierro[SOMBRA]);
      p.caja(x - 14, y + 1, 28, 2, hierro[BASE]);
      for (const i of [-14, -1, 12]) p.caja(x + i, y + 3, 3, 2, hierro[HONDA]);
      mullido(p, x - 17, cadera - 36, 34, 44, ASIENTO.estudio, 6);
      for (const s of [-15, 12]) p.caja(x + s, cadera - 28, 3, 28, escala(SALA.neon)[BASE]);
      mullido(p, x - 9, cadera - 45, 18, 11, ASIENTO.estudio, 3);
      return;
    }
    default: {
      const e = escala(ASIENTO.puf);
      p.bola(x, cadera - 2, 27, 20, (u, v) =>
        v > 0.5 || u > 0.72 ? e[SOMBRA] : u + v < -0.75 ? e[LUZ] : e[BASE]
      );
      for (const s of [-15, 0, 15])
        p.linea(x + s * 0.4, cadera - 21, x + s, cadera + 10, e[SOMBRA]);
    }
  }
}

/** Los brazos, que van por delante. */
export function delante(p: Pixeles, asiento: Asiento, x: number, y: number) {
  const cadera = y - 13;
  switch (asiento) {
    case 'sillon':
      for (const i of [-26, 18]) {
        mullido(p, x + i, cadera - 7, 8, 18, ASIENTO.sillon, 3);
        p.caja(x + i + 2, y - 2, 3, 4, escala(SALA.nogal)[SOMBRA]);
        p.caja(x + i + 3, cadera - 4, 2, 2, escala(MATERIAL.laton)[BRILLO]);
      }
      return;
    case 'sofa':
      for (const i of [-54, 44]) mullido(p, x + i, cadera - 12, 11, 23, ASIENTO.sofa, 3);
      return;
    case 'mecedora': {
      const e = escala(ASIENTO.mecedora);
      for (const s of [-22, 18]) {
        p.caja(x + s, cadera - 8, 5, 3, e[LUZ]);
        p.caja(x + s, cadera - 5, 5, 1, e[HONDA]);
        p.caja(x + s + 1, cadera - 4, 3, 14, e[BASE]);
        // El balancín.
        for (let i = -7; i < 9; i++)
          p.caja(x + s + 2 + i, y + 1 - Math.round((i * i) / 26), 1, 2, e[SOMBRA]);
      }
      return;
    }
    case 'estudio': {
      const e = escala(MATERIAL.hierro);
      for (const s of [-22, 17]) {
        p.caja(x + s, cadera - 7, 6, 3, e[LUZ]);
        p.caja(x + s + 2, cadera - 4, 2, 8, e[SOMBRA]);
      }
      return;
    }
    default:
  }
}
