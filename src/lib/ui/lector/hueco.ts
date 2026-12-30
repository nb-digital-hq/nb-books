/**
 * El hueco que el texto deja en una esquina de lo que se ve, para que algo quepa ahí
 * sin taparlo: el ajuste «cuadrado» de un procesador de textos, con la imagen quieta en
 * la pantalla y el libro corriendo a su alrededor.
 *
 * **El texto del capítulo no cambia ni en un carácter.** Es el sistema de coordenadas de
 * las marcas y de la posición. Lo que se añade son elementos flotantes vacíos delante de
 * él, y el que parte los renglones a su lado es el navegador.
 *
 * En continuo hay uno: un separador sin ancho lo baja hasta donde está la esquina, y al
 * desplazarse solo cambia el alto del separador. En páginas hay una pareja por página:
 * los flotantes se reparten entre las columnas igual que el texto, y como cada pareja
 * mide lo que una página, el hueco cae siempre en la misma esquina.
 *
 * Una imagen no se parte como un renglón: la que no cabe al lado saltaría por debajo, y en
 * una página podría no caber en ninguna. Mientras hay hueco, su tope son dos variables que
 * la hoja de estilos aplica: `--imagen-ancho` y `--imagen-alto`. La que va dentro de una
 * figura o de una cita con sangrado tiene además menos sitio: `--metida` es cuánto.
 *
 * Se usa también en NB Books Mobile, que lo empaqueta desde aquí: por eso no importa nada.
 */

export interface Hueco {
  arriba: boolean;
  derecha: boolean;
  /** Desde el borde de lo que se ve, con el aire que lo separa del texto. */
  ancho: number;
  alto: number;
}

const BLOQUES = 'p, h1, h2, h3, h4, h5, h6, li, blockquote, pre, dd, dt, figcaption, td, th';

const IMAGENES = 'img, svg, video';

const quitarSiHay = (nodo: Element | null) => nodo?.remove();

export class HuecoEnElTexto {
  #hueco: Hueco | null = null;
  #paginado = false;
  /** Lo que se añade delante del texto. */
  #delante: HTMLElement | null = null;
  #separador: HTMLElement | null = null;
  #flotante: HTMLElement | null = null;
  #bloques: HTMLElement[] = [];
  /** Lo que se ha corrido el texto sin tocar el desplazamiento, mientras se mueve. */
  #corrido = 0;

  constructor(
    readonly marco: HTMLElement,
    readonly lienzo: HTMLElement,
    /** Con menos sitio que este al lado, en cuerpos de letra, el texto pasa por debajo. */
    readonly minimo = 11
  ) {}

  /** Lo pone, lo cambia o lo quita. Lo que se estaba leyendo sigue a la vista. */
  poner(hueco: Hueco | null, paginado: boolean): void {
    if (!hueco && !this.#hueco) return;
    this.#conservando(() => {
      this.#limpiar();
      this.#hueco = hueco;
      this.#paginado = paginado;
      if (hueco) this.#montar(hueco);
    });
  }

  /** Cambió el capítulo, la letra o el tamaño de lo que se ve. */
  rehacer(): void {
    this.poner(this.#hueco, this.#paginado);
  }

  /** Al desplazarse. Devuelve si el texto se ha recolocado. */
  mover(): boolean {
    const h = this.#hueco;
    if (!h || this.#paginado || !this.#delante?.isConnected) return false;
    const { marco } = this;
    const alFinal = marco.scrollTop + marco.clientHeight >= marco.scrollHeight - 2;
    if (!h.arriba) {
      const cambio = this.#bajar(h);
      // Junto a la esquina caben menos letras por renglón y el capítulo se alarga: quien
      // había llegado al final sigue en él.
      if (cambio && alFinal) {
        marco.scrollTop = marco.scrollHeight;
        this.#bajar(h);
      }
      return cambio;
    }
    // Arriba, los renglones cambian de ancho por encima de lo que se está leyendo: lo
    // de debajo se queda donde estaba.
    const ancla = this.#primeroBajo(this.marco.getBoundingClientRect().top + h.alto);
    const antes = ancla?.getBoundingClientRect().top ?? 0;
    let cambio = false;
    for (let vez = 0; vez < 3; vez++) {
      cambio = this.#bajar(h) || cambio;
      const salto = ancla ? Math.round(ancla.getBoundingClientRect().top - antes) : 0;
      if (!salto || vez === 2) break;
      this.#correr(this.#corrido - salto);
    }
    return cambio;
  }

  /**
   * Al parar de desplazarse, lo corrido pasa a ser desplazamiento de verdad. Antes no:
   * tocarlo a mitad cortaría la inercia. Devuelve si el texto se ha recolocado.
   */
  asentar(): boolean {
    const corrido = this.#corrido;
    if (!corrido) return false;
    this.#correr(0);
    this.marco.scrollTop -= corrido;
    this.mover();
    return true;
  }

  /**
   * Cuánto hay que desplazarse, en continuo, para dejar algo a esa altura. Es para ir
   * despacio: con la esquina abajo, lo que hoy está detrás de ella sube al pasarla, y se
   * sabe yendo y volviendo antes de que nada se pinte.
   */
  distancia(caja: () => DOMRect | null | undefined, y: number): number {
    const c = caja();
    if (!c) return 0;
    const h = this.#hueco;
    // Por debajo de la de arriba: a su lado, al recolocarse el texto se iría.
    if (!h || h.arriba || this.#paginado) {
      return c.top - this.marco.getBoundingClientRect().top - Math.max(y, h?.arriba ? h.alto : 0);
    }
    const antes = this.marco.scrollTop;
    this.llevar(caja, y);
    const va = this.marco.scrollTop - antes;
    this.marco.scrollTop = antes;
    this.#bajar(h);
    return va;
  }

  /**
   * En continuo, deja algo a esa altura de lo que se ve. Al moverse, el texto se recoloca y
   * lo que se buscaba puede haber cambiado de sitio: se corrige hasta que está.
   */
  llevar(caja: () => DOMRect | null | undefined, y: number): void {
    this.asentar();
    const h = this.#hueco;
    for (let vez = 0; vez < 4; vez++) {
      const c = caja();
      if (!c) return;
      const falta = c.top - this.marco.getBoundingClientRect().top - y;
      if (vez > 0 && Math.abs(falta) < 1) return;
      this.marco.scrollTop += falta;
      if (!h || this.#paginado || !this.#delante?.isConnected || !this.#bajar(h)) return;
    }
  }

  #correr(px: number) {
    this.#corrido = px;
    this.lienzo.style.translate = px ? `0 ${px}px` : '';
  }

  #limpiar() {
    if (this.#corrido) {
      this.marco.scrollTop -= this.#corrido;
      this.#correr(0);
    }
    this.#limitarImagenes(null, null);
    for (const e of this.lienzo.querySelectorAll<HTMLElement>(IMAGENES))
      e.style.removeProperty('--metida');
    this.marco.style.removeProperty('overflow-anchor');
    this.lienzo.style.removeProperty('list-style-position');
    quitarSiHay(this.#delante);
    this.#delante = this.#separador = this.#flotante = null;
    this.#bloques = [];
  }

  #limitarImagenes(ancho: number | null, alto: number | null) {
    const poner = (clave: string, px: number | null) => {
      if (px === null) this.lienzo.style.removeProperty(clave);
      else this.lienzo.style.setProperty(clave, `${Math.max(48, Math.floor(px))}px`);
    };
    poner('--imagen-ancho', ancho);
    poner('--imagen-alto', alto);
  }

  /**
   * Cuánto se mete, por el lado contrario a la esquina, lo que contiene a cada imagen: es
   * lo que le falta para tener el sitio de un párrafo. Se mide antes de apartar nada.
   */
  #medirMetidas(h: Hueco) {
    const ancho = this.marco.clientWidth || 1;
    const origen = this.lienzo.getBoundingClientRect().left;
    const borde = (e: Element) => {
      const [r, c] = [e.getClientRects()[0], getComputedStyle(e)];
      if (!r) return null;
      const dentro = Number.parseFloat(h.derecha ? c.paddingLeft : c.paddingRight) || 0;
      const x = h.derecha ? r.left + dentro : r.right - dentro;
      // En páginas, dentro de la suya.
      return this.#paginado ? x - Math.floor((r.left - origen) / ancho) * ancho : x;
    };
    const parrafo = this.lienzo.querySelector('p');
    const limite = parrafo && borde(parrafo);
    if (limite === null) return;
    for (const e of this.lienzo.querySelectorAll<HTMLElement>(IMAGENES)) {
      const suyo = e.parentElement === this.lienzo ? null : borde(e.parentElement as Element);
      if (suyo === null) continue;
      const metida = h.derecha ? suyo - limite : limite - suyo;
      if (metida >= 1) e.style.setProperty('--metida', `${Math.ceil(metida)}px`);
    }
  }

  #pieza(lado: string, caja: boolean): HTMLElement {
    const e = document.createElement('div');
    e.style.cssText = `float:${lado};clear:${lado};width:0;height:0;margin:0;padding:0;border:0;${caja ? 'break-inside:avoid' : ''}`;
    return e;
  }

  #montar(h: Hueco) {
    this.#medirMetidas(h);
    // El punto de una lista va fuera de su renglón: quedaría solo, al otro lado de la esquina.
    if (!h.derecha) this.lienzo.style.setProperty('list-style-position', 'inside');
    this.#delante = document.createElement('div');
    this.#delante.setAttribute('aria-hidden', 'true');
    this.#delante.style.display = 'contents';
    this.lienzo.prepend(this.#delante);
    if (this.#paginado) {
      this.#repartir(h);
      return;
    }
    // Chromium sujeta lo que se ve cuando algo cambia de sitio. Aquí lo que cambia es el
    // hueco, que baja con el desplazamiento: sujetarlo lo haría correr sin fin.
    this.marco.style.setProperty('overflow-anchor', 'none');
    const lado = h.derecha ? 'right' : 'left';
    this.#separador = this.#pieza(lado, false);
    this.#flotante = this.#pieza(lado, true);
    this.#delante.append(this.#separador, this.#flotante);
    this.#bloques = [...this.lienzo.querySelectorAll<HTMLElement>(BLOQUES)];
    this.#bajar(h);
  }

  /** Donde va el texto, sin sus márgenes, en coordenadas de la ventana. */
  #caja() {
    const [r, c] = [this.lienzo.getBoundingClientRect(), getComputedStyle(this.lienzo)];
    const de = (v: string) => Number.parseFloat(v) || 0;
    return {
      izquierda: r.left + de(c.paddingLeft),
      derecha: r.right - de(c.paddingRight),
      arriba: r.top + de(c.paddingTop),
      margenes: [de(c.paddingTop), de(c.paddingBottom)] as const,
      alto: r.height - de(c.paddingTop) - de(c.paddingBottom),
      minimo: this.minimo * de(c.fontSize)
    };
  }

  /** En continuo: lleva el hueco a donde está la esquina ahora. */
  #bajar(h: Hueco): boolean {
    const [s, f] = [this.#separador, this.#flotante];
    if (!s || !f) return false;
    const [m, c] = [this.marco.getBoundingClientRect(), this.#caja()];
    const [ancho, alto] = [this.marco.clientWidth, this.marco.clientHeight];
    let w = h.derecha ? c.derecha - (m.left + ancho - h.ancho) : m.left + h.ancho - c.izquierda;
    const cabe = c.derecha - c.izquierda;
    const entero = w > 0 && cabe - w < c.minimo;
    this.#limitarImagenes(w > 0 && !entero ? cabe - w : null, null);
    if (entero) w = cabe;
    const y = (h.arriba ? m.top : m.top + alto - h.alto) - c.arriba;
    // Lo que queda por encima del primer renglón no hay que apartarlo.
    const queda = h.alto + Math.min(0, y);
    const poner = (e: HTMLElement, clave: 'width' | 'height', px: number) => {
      const v = `${Math.max(0, px)}px`;
      if (e.style[clave] === v) return false;
      e.style[clave] = v;
      return true;
    };
    const hay = w > 0 && queda > 0;
    return [
      poner(s, 'height', hay ? y : 0),
      poner(f, 'width', hay ? w : 0),
      poner(f, 'height', hay ? queda : 0)
    ].includes(true);
  }

  /** En páginas: la misma esquina en todas, y ni una página de más. */
  #repartir(h: Hueco) {
    const delante = this.#delante;
    // Dónde acaba el texto. Una señal puesta detrás pasaría sola a otra página cuando la
    // última línea cae justo al pie.
    const ultimo = [...this.lienzo.children]
      .reverse()
      .find(
        (e) =>
          e !== delante && e.getClientRects().length && getComputedStyle(e).position !== 'absolute'
      );
    if (!delante || !ultimo) return;
    const ancho = this.marco.clientWidth;
    const c = this.#caja();
    const alto = Math.round(h.alto - (h.arriba ? c.margenes[0] : c.margenes[1]));
    const { w, libre } = this.#anchoEnPagina(h, c.minimo, ancho);
    if (w <= 0 || alto <= 0 || alto >= c.alto || ancho <= 0) return;
    const lado = h.derecha ? 'right' : 'left';
    const pareja = () => {
      const [hueco, resto] = [this.#pieza(lado, true), this.#pieza(lado, false)];
      hueco.style.width = `${w}px`;
      hueco.style.height = `${alto}px`;
      resto.style.height = `${c.alto - alto}px`;
      return h.arriba ? [hueco, resto] : [resto, hueco];
    };
    const paginas = () => {
      const x = [...ultimo.getClientRects()].at(-1)?.left ?? 0;
      return Math.floor((x - this.lienzo.getBoundingClientRect().left + 1) / ancho) + 1;
    };
    // Al apartar el texto salen más páginas, y esas también llevan su hueco. Si algo no cabe
    // en lo que queda libre de ninguna, saldrían sin fin.
    const llenar = () => {
      let puestas = 0;
      for (let vez = 0; ; vez++) {
        const hay = paginas();
        if (hay <= puestas) return puestas;
        if ((vez > 3 && hay > puestas + 2) || vez > 40) return 0;
        const faltan = hay - puestas;
        delante.append(...Array.from({ length: faltan }, pareja).flat());
        puestas = hay;
      }
    };
    const debajo = c.alto - alto - c.minimo / 4;
    // Lo que no cabe suele ser una imagen: más pequeña, y si no, mejor sin hueco.
    for (const parte of [1, 0.7, 0.4]) {
      this.#limitarImagenes(libre && libre * parte, libre === null ? debajo * parte : null);
      const puestas = llenar();
      // Las que sobran abrirían páginas en blanco detrás del final.
      for (let sobran = (puestas - paginas()) * 2; sobran > 0; sobran--) {
        delante.lastElementChild?.remove();
      }
      if (puestas) return;
      delante.replaceChildren();
    }
    this.#limpiar();
  }

  /**
   * Cuánto se mete la esquina en el texto, que en una página ancha va centrado, y cuánto
   * queda libre a su lado; nulo si es tan poco que el texto pasa por debajo.
   */
  #anchoEnPagina(h: Hueco, minimo: number, ancho: number): { w: number; libre: number | null } {
    // Un párrafo antes que un título: es el que da la medida de los renglones.
    const bloque =
      this.lienzo.querySelector<HTMLElement>('p') ??
      this.lienzo.querySelector<HTMLElement>(BLOQUES);
    const r = bloque?.getClientRects()[0];
    const lienzo = this.lienzo.getBoundingClientRect();
    const c = this.#caja();
    const [margenIzq, margenDer] = [c.izquierda - lienzo.left, lienzo.right - c.derecha];
    const w = h.ancho - (h.derecha ? margenDer : margenIzq);
    if (!bloque || !r) return { w, libre: ancho - h.ancho - margenIzq - margenDer };
    const estilo = getComputedStyle(bloque);
    const x = (r.left - lienzo.left) % ancho;
    const izquierda = x + (Number.parseFloat(estilo.paddingLeft) || 0);
    const derecha = x + r.width - (Number.parseFloat(estilo.paddingRight) || 0);
    const entra = h.derecha ? derecha - (ancho - h.ancho) : h.ancho - izquierda;
    if (entra <= 0) return { w: 0, libre: null };
    const libre = derecha - izquierda - entra;
    return libre < minimo ? { w: ancho - margenIzq - margenDer, libre: null } : { w, libre };
  }

  /** El primer bloque que empieza por debajo de esa altura. Van en orden: se busca a medias. */
  #primeroBajo(y: number): HTMLElement | null {
    let [a, b] = [0, this.#bloques.length];
    while (a < b) {
      const m = (a + b) >> 1;
      if ((this.#bloques[m] as HTMLElement).getBoundingClientRect().top < y) a = m + 1;
      else b = m;
    }
    return this.#bloques[a] ?? null;
  }

  /** Hace un cambio y deja a la vista la misma letra que había. */
  #conservando(hacer: () => void) {
    const { marco } = this;
    const m = marco.getBoundingClientRect();
    const alPrincipio = marco.scrollTop < 1 && marco.scrollLeft < 1;
    const letra = alPrincipio || !m.width ? null : this.#letraEn(m);
    const donde = () => letra?.getBoundingClientRect();
    const antes = donde();
    hacer();
    const ahora = donde();
    if (!antes || !ahora) return;
    if (this.#paginado) {
      const ancho = marco.clientWidth;
      const x = ahora.left - this.lienzo.getBoundingClientRect().left;
      marco.scrollLeft = Math.floor((x + 1) / ancho) * ancho;
    } else {
      marco.scrollTop += ahora.top - antes.top;
      this.#bajar(this.#hueco ?? { arriba: false, derecha: false, ancho: 0, alto: 0 });
    }
  }

  /** La primera letra que se ve, bajando por el centro. */
  #letraEn(m: DOMRect): Range | null {
    for (let y = m.top + 8; y < m.bottom; y += 24) {
      const r = document.caretRangeFromPoint?.(m.left + m.width / 2, y);
      if (r?.startContainer.nodeType === Node.TEXT_NODE && this.lienzo.contains(r.startContainer)) {
        const fin = Math.min(r.startOffset + 1, (r.startContainer as Text).length);
        r.setStart(r.startContainer, Math.max(0, fin - 1));
        r.setEnd(r.startContainer, fin);
        return r;
      }
    }
    return null;
  }
}
