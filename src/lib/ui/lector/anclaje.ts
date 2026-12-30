/**
 * Por qué párrafo va la lectura, y a cuál se vuelve.
 *
 * Las dos cosas están juntas porque tienen que dar lo mismo: si al volver se deja a la
 * vista un párrafo y al mirar se apunta otro, cada vez que se abre el libro se retrocede.
 *
 * Se usa también en NB Books Mobile, que lo empaqueta desde aquí: por eso no importa nada.
 */

/** Texto comparable: sin espacios repetidos ni diferencias de mayúsculas. */
function normal(t: string | null | undefined): string {
  return (t ?? '').replace(/\s+/g, ' ').trim().toLowerCase();
}

/**
 * En cuál de los textos está la cita, o -1. Los textos son los párrafos del capítulo, en
 * orden, y `progresion` es por qué parte de él iba, de 0 a 1.
 *
 * La cita puede ser el párrafo entero o, si se estaba escuchando, una frase de dentro. Si
 * aparece varias veces manda la más cercana, contando letras y no párrafos: diez líneas de
 * diálogo no son medio capítulo. Solo si no está se acepta un comienzo parecido, que es lo
 * que queda cuando el texto cambió un poco.
 */
export function parrafoDe(textos: string[], cita: string, progresion: number): number {
  const buscada = normal(cita);
  if (buscada.length < 4) return -1;
  const suyos = textos.map(normal);
  const total = suyos.reduce((n, t) => n + t.length, 0) || 1;
  const [exactos, parecidos] = [new MasCercano(progresion), new MasCercano(progresion)];
  let desde = 0;
  suyos.forEach((texto, i) => {
    for (let en = texto.indexOf(buscada); en >= 0; en = texto.indexOf(buscada, en + 1)) {
      // A igual distancia, el que es la cita entera y no uno que la nombra.
      exactos.mirar(i, (desde + en) / total, texto === buscada ? 0 : 0.003);
    }
    if (texto.length >= 8 && buscada.startsWith(texto.slice(0, 40)))
      parecidos.mirar(i, desde / total);
    desde += texto.length;
  });
  return exactos.cual >= 0 ? exactos.cual : parecidos.cual;
}

class MasCercano {
  cual = -1;
  #lejos = Number.POSITIVE_INFINITY;
  constructor(readonly donde: number) {}

  mirar(i: number, sitio: number, de = 0): void {
    const lejos = Math.abs(sitio - this.donde) + de;
    if (lejos < this.#lejos) [this.cual, this.#lejos] = [i, lejos];
  }
}

/**
 * Si de un párrafo se ve lo bastante para decir que se va por él. La última línea del
 * anterior, asomando arriba, no cuenta.
 */
export function seLee(
  caja: { top: number; bottom: number },
  arriba: number,
  abajo: number
): boolean {
  const alto = caja.bottom - caja.top;
  return caja.bottom - arriba > Math.min(alto * 0.75, 20) && caja.top < abajo;
}
