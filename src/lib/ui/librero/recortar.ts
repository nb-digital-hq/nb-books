/**
 * Los puntos suspensivos de los títulos que van en dos renglones.
 *
 * `text-overflow` solo los pone al recortar un renglón a lo largo, y `line-clamp` no
 * sirve de canto en WebKitGTK (ver `ui-conventions.md`): sin esto, «El sabueso de los
 * Baskerville» se quedaba en «El sabueso de los», como si acabara ahí.
 */

/** Un título puesto en su lomo: se cambia y se mira si cabe. */
export interface Rotulado {
  titulo: string;
  poner: (texto: string) => void;
  seSale: () => boolean;
}

/** Las `n` primeras palabras, sin dejar un signo colgando antes de los puntos. */
export function primeras(palabras: readonly string[], n: number): string {
  const texto = palabras.slice(0, n).join(' ');
  return `${texto.replace(/[\s([,:;.–—-]+$/u, '')}…`;
}

/**
 * Deja en cada lomo todas las palabras del título que quepan.
 *
 * Se busca en todos a la vez, escribiendo primero y midiendo después: así son unas
 * pocas maquetaciones para el librero, y no unas pocas por lomo.
 */
export function recortar(lomos: readonly Rotulado[]): void {
  for (const l of lomos) l.poner(l.titulo);
  const largos = lomos
    .filter((l) => l.seSale())
    .map((l) => {
      const palabras = l.titulo.split(/\s+/u).filter(Boolean);
      return { l, palabras, caben: 1, sobran: palabras.length };
    })
    .filter((t) => t.palabras.length > 1);
  for (;;) {
    const vivos = largos.filter((t) => t.sobran - t.caben > 1);
    if (vivos.length === 0) break;
    const prueba = vivos.map((t) => ({ t, k: (t.caben + t.sobran) >> 1 }));
    for (const { t, k } of prueba) t.l.poner(primeras(t.palabras, k));
    const salen = prueba.map(({ t }) => t.l.seSale());
    prueba.forEach(({ t, k }, i) => {
      if (salen[i]) t.sobran = k;
      else t.caben = k;
    });
  }
  for (const t of largos) t.l.poner(primeras(t.palabras, t.caben));
}

/** Los títulos de un librero ya pintado. El entero está en `data-titulo`. */
export function recortarTitulos(raiz: ParentNode): void {
  const nodos = [...raiz.querySelectorAll<HTMLElement>('.nb-tomo-titulo > span')];
  recortar(
    nodos.map((n) => ({
      titulo: n.dataset.titulo ?? '',
      poner: (texto) => {
        const nodo = n.firstChild;
        if (nodo instanceof Text && nodo.data !== texto) nodo.data = texto;
      },
      // En un renglón los puntos los pone el motor.
      seSale: () => n.parentElement?.dataset.dos !== undefined && n.scrollWidth > n.clientWidth + 1
    }))
  );
}
