/**
 * Lo justo de Ogg y Opus para partir un audio largo en otros cortos, sin volver a
 * codificar: se leen los paquetes y se vuelven a envolver. Puro: no toca el DOM.
 *
 * Referencias: RFC 3533 (Ogg), RFC 7845 (Opus en Ogg) y RFC 6716, sección 3.1 (la
 * duración de un paquete sale de su primer byte).
 */

/** Muestras por milisegundo: Opus cuenta siempre a 48 kHz. */
const POR_MS = 48;
/** Cuántos paquetes van en una página: uno por segundo de voz a 20 ms. */
const POR_PAGINA = 50;

export interface OpusLeido {
  datos: Uint8Array;
  cabeza: Uint8Array;
  etiquetas: Uint8Array;
  /** Dónde empieza y cuánto mide cada paquete, y en qué muestra empieza a sonar. */
  desde: Int32Array;
  largo: Int32Array;
  muestra: Float64Array;
  paquetes: number;
  /** Muestras en total, con las del principio que se descartan. */
  total: number;
  previas: number;
}

/** Muestras que dura un paquete, por su primer byte; `0` si no es válido. */
export function muestrasDe(primero: number, segundo: number): number {
  const modo = primero >> 3;
  // SILK llega a 60 ms, el híbrido va de 10 a 20 y CELT baja hasta 2,5.
  const tramas = modo < 12 ? [480, 960, 1920, 2880] : modo < 16 ? [480, 960] : [120, 240, 480, 960];
  const trama = tramas[modo % tramas.length] ?? 0;
  const codigo = primero & 3;
  return trama * (codigo === 0 ? 1 : codigo < 3 ? 2 : segundo & 63);
}

/** Dónde está cada paquete de un Ogg, o `null` si no lo es o está incompleto. */
function paquetesDe(datos: Uint8Array): { desde: number; largo: number }[] | null {
  const vista = new DataView(datos.buffer, datos.byteOffset, datos.byteLength);
  const paquetes: { desde: number; largo: number }[] = [];
  let o = 0;
  while (o + 27 <= datos.length) {
    // Un paquete a caballo entre dos páginas no lo escribe NB Books: no se adivina.
    if (vista.getUint32(o) !== 0x4f676753 || ((datos[o + 5] ?? 0) & 1) !== 0) return null;
    const tabla = datos.subarray(o + 27, o + 27 + (datos[o + 26] ?? 0));
    let p = o + 27 + tabla.length;
    let largo = 0;
    for (const n of tabla) {
      largo += n;
      if (n === 255) continue;
      if (largo > 0) paquetes.push({ desde: p, largo });
      p += largo;
      largo = 0;
    }
    if (largo !== 0 || p > datos.length) return null;
    o = p;
  }
  return paquetes;
}

/** Los paquetes de un Ogg Opus, o `null` si no lo es o está incompleto. */
export function leerOpus(datos: Uint8Array): OpusLeido | null {
  const [cabeza, etiquetas, ...voz] = paquetesDe(datos) ?? [];
  if (!cabeza || !etiquetas || voz.length === 0) return null;
  const parte = (x: { desde: number; largo: number }) => datos.subarray(x.desde, x.desde + x.largo);
  if (new TextDecoder().decode(parte(cabeza).subarray(0, 8)) !== 'OpusHead') return null;

  let total = 0;
  const muestra = new Float64Array(voz.length);
  for (const [i, { desde }] of voz.entries()) {
    muestra[i] = total;
    const dura = muestrasDe(datos[desde] ?? 0, datos[desde + 1] ?? 0);
    if (dura === 0) return null;
    total += dura;
  }
  const inicio = parte(cabeza);
  return {
    datos,
    cabeza: inicio,
    etiquetas: parte(etiquetas),
    desde: Int32Array.from(voz, (x) => x.desde),
    largo: Int32Array.from(voz, (x) => x.largo),
    muestra,
    paquetes: voz.length,
    total,
    previas: (inicio[10] ?? 0) | ((inicio[11] ?? 0) << 8)
  };
}

/** En qué milisegundo de lo que se oye empieza un paquete. */
export const msDe = (o: OpusLeido, paquete: number): number =>
  Math.max(0, ((o.muestra[paquete] ?? o.total) - o.previas) / POR_MS);

/**
 * Dónde partir: tramos de unos `cadaMs`, cada corte en el silencio más claro del
 * último tramo de `margenMs`. En Opus de caudal variable, callar son paquetes
 * diminutos: se busca el grupo de 200 ms que menos ocupa.
 */
export function cortes(o: OpusLeido, cadaMs = 300_000, margenMs = 20_000): number[] {
  const salida = [0];
  const fin = msDe(o, o.paquetes);
  for (let i = 0; msDe(o, i) + cadaMs + margenMs < fin; ) {
    const limite = msDe(o, i) + cadaMs;
    const corte = masCallado(o, primeroDesde(o, limite - margenMs), primeroDesde(o, limite));
    if (corte <= i) break;
    salida.push(corte);
    i = corte;
  }
  return salida;
}

/** El primer paquete que empieza en `ms` o después. */
function primeroDesde(o: OpusLeido, ms: number): number {
  let a = 0;
  let b = o.paquetes;
  while (a < b) {
    const m = (a + b) >> 1;
    if (msDe(o, m) < ms) a = m + 1;
    else b = m;
  }
  return a;
}

/** El centro de los diez paquetes seguidos que menos ocupan entre dos dados. */
function masCallado(o: OpusLeido, desde: number, hasta: number): number {
  let mejor = hasta;
  let menos = Number.POSITIVE_INFINITY;
  for (let k = desde; k + 10 <= hasta; k++) {
    const ocupa = o.largo.subarray(k, k + 10).reduce((s, n) => s + n, 0);
    if (ocupa < menos) {
      menos = ocupa;
      mejor = k + 5;
    }
  }
  return mejor;
}

const CRC = (() => {
  const t = new Uint32Array(256);
  for (let i = 0; i < 256; i++) {
    let r = i << 24;
    for (let k = 0; k < 8; k++) r = r & 0x80000000 ? (r << 1) ^ 0x04c11db7 : r << 1;
    t[i] = r >>> 0;
  }
  return t;
})();

function pagina(
  paquetes: Uint8Array[],
  numero: number,
  posicion: number,
  marca: number
): Uint8Array {
  const tabla: number[] = [];
  let cuerpo = 0;
  for (const p of paquetes) {
    for (let n = p.length; n >= 255; n -= 255) tabla.push(255);
    tabla.push(p.length % 255);
    cuerpo += p.length;
  }
  const b = new Uint8Array(27 + tabla.length + cuerpo);
  const v = new DataView(b.buffer);
  v.setUint32(0, 0x4f676753);
  b[5] = marca;
  v.setBigUint64(6, BigInt(posicion), true);
  v.setUint32(14, 0x4e42, true);
  v.setUint32(18, numero, true);
  b[26] = tabla.length;
  b.set(tabla, 27);
  let p = 27 + tabla.length;
  for (const x of paquetes) {
    b.set(x, p);
    p += x.length;
  }
  let crc = 0;
  for (let i = 0; i < b.length; i++)
    crc = ((crc << 8) ^ (CRC[((crc >>> 24) ^ (b[i] ?? 0)) & 255] ?? 0)) >>> 0;
  v.setUint32(22, crc, true);
  return b;
}

/** Un Ogg Opus completo con los paquetes `[desde, hasta)`, que empieza en el segundo cero. */
export function componer(o: OpusLeido, desde: number, hasta: number): Uint8Array[] {
  const cabeza = o.cabeza.slice();
  // Lo que se descarta al principio solo está en el primer tramo.
  const previas = desde === 0 ? o.previas : 0;
  cabeza[10] = previas & 255;
  cabeza[11] = previas >> 8;
  const paginas = [pagina([cabeza], 0, 0, 2), pagina([o.etiquetas], 1, 0, 0)];
  const base = o.muestra[desde] ?? 0;
  let i = desde;
  while (i < hasta) {
    const grupo: Uint8Array[] = [];
    let trozos = 0;
    while (i < hasta && grupo.length < POR_PAGINA) {
      const n = o.largo[i] ?? 0;
      const suyos = Math.floor(n / 255) + 1;
      if (trozos + suyos > 255) break;
      trozos += suyos;
      grupo.push(o.datos.subarray(o.desde[i] ?? 0, (o.desde[i] ?? 0) + n));
      i++;
    }
    const fin = (o.muestra[i] ?? o.total) - base;
    paginas.push(pagina(grupo, paginas.length, fin, i >= hasta ? 4 : 0));
  }
  return paginas;
}
