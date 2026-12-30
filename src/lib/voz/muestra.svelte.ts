import type { Locator } from '$lib/bindings';

import type { ProveedorDeVoz } from './contrato';
import { idiomaBase } from './eleccion';

const FRASES: Record<string, string> = {
  es: 'Hoy abrimos un libro nuevo. ¿Buscaste un buen lugar? Yo leo, y tú imaginas.',
  en: 'Today we open a new book. Have you found a good spot? I will read, and you imagine.',
  pt: 'Hoje abrimos um livro novo. Já encontrou um bom lugar? Eu leio, e você imagina.',
  fr: 'Aujourd’hui, nous ouvrons un nouveau livre. Je lis, et vous imaginez.',
  it: 'Oggi apriamo un libro nuovo. Io leggo, e tu immagini.',
  de: 'Heute öffnen wir ein neues Buch. Ich lese, und du stellst es dir vor.'
};

/** No sale de ningún libro. */
const SIN_SITIO: Locator = {
  version: 1,
  href: '',
  mediaType: '',
  title: null,
  locations: {},
  text: null
};

/** Lejos de los de cualquier capítulo: el aviso de que acabó llega con este número. */
const BLOQUE = 1_000_000;

/** Lo que dice una voz al probarla, en su idioma si hay frase para él. */
export const fraseDeMuestra = (idioma: string): string =>
  FRASES[idiomaBase(idioma)] ?? (FRASES.en as string);

/**
 * Oír cómo suena una voz, de una en una.
 *
 * El audio se trae con `fetch` y se sirve como `blob:` por lo que explica `archivo.ts`:
 * WebKitGTK no reproduce medios servidos por el esquema de la aplicación.
 */
export class MuestraDeVoz {
  /** De quién es la que suena o se está preparando. */
  suena = $state<string | null>(null);
  /** Pedida y todavía callada: generarla puede llevar unos segundos. */
  preparando = $state(false);

  private callar: (() => void) | null = null;
  /** Cada petición es otra, aunque sea de la misma voz: la que llega tarde no suena. */
  private turno = 0;

  /** `alEmpezar` calla lo que estuviera leyendo: dos voces a la vez no se entienden. */
  constructor(private readonly alEmpezar: () => void = () => {}) {}

  /** La empieza, o la calla si ya era la suya. */
  async alternar(id: string, pedir: () => Promise<string>): Promise<void> {
    if (this.suena === id) this.parar();
    else await this.tocar(id, pedir);
  }

  /** La empieza desde el principio. `pedir` devuelve la dirección del audio. */
  async tocar(id: string, pedir: () => Promise<string>): Promise<void> {
    const mio = this.empezar(id);
    try {
      const respuesta = await fetch(await pedir());
      if (!respuesta.ok) throw new Error('sin audio');
      const fuente = URL.createObjectURL(await respuesta.blob());
      if (mio !== this.turno) {
        URL.revokeObjectURL(fuente);
        return;
      }
      const audio = new Audio(fuente);
      this.callar = () => {
        audio.onended = null;
        audio.pause();
        URL.revokeObjectURL(fuente);
      };
      audio.onended = () => this.parar();
      await audio.play();
      if (mio === this.turno) this.preparando = false;
    } catch (e) {
      // Callarla mientras empezaba no es un fallo: solo lo es si seguía siendo la suya.
      if (mio !== this.turno) return;
      this.parar();
      throw e;
    }
  }

  /** Lo mismo con una voz del sistema, que habla ella y no entrega un archivo. */
  async decir(id: string, proveedor: ProveedorDeVoz, texto: string): Promise<void> {
    const mio = this.empezar(id);
    this.callar = () => proveedor.parar();
    await new Promise<void>((bien, mal) => {
      proveedor.hablar(
        { bloque: BLOQUE + mio, texto, locator: SIN_SITIO },
        { voz: id, velocidad: 1 },
        {
          alAvanzar: () => {
            if (mio === this.turno) this.preparando = false;
          },
          alTerminarTramo: () => {
            if (mio === this.turno) this.parar();
            bien();
          },
          alFallar: (motivo) => {
            if (mio !== this.turno || motivo === 'interrumpida') return bien();
            this.parar();
            mal(new Error(motivo));
          }
        }
      );
    });
  }

  parar(): void {
    this.turno += 1;
    const callar = this.callar;
    this.callar = null;
    this.suena = null;
    this.preparando = false;
    callar?.();
  }

  private empezar(id: string): number {
    this.parar();
    this.alEmpezar();
    this.suena = id;
    this.preparando = true;
    return this.turno;
  }
}
