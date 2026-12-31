/**
 * Un audio largo que por dentro son varios cortos y por fuera se maneja como un `<audio>`.
 *
 * WebKitGTK 2.54.6 pierde la posición al saltar dentro de un audio que pasa de un par de
 * megabytes: por `blob:` cae minutos más adelante y en silencio, y por la dirección de la
 * aplicación se queda parado. Con un archivo que le cabe entero salta bien, así que un
 * audiolibro se le entrega de cinco en cinco minutos, cortado en los silencios.
 */
import { componer, cortes, leerOpus, msDe, type OpusLeido } from './ogg';

/** Lo que NB Books usa de un `<audio>`. */
export type AudioDeLectura = Pick<
  HTMLAudioElement,
  | 'currentTime'
  | 'defaultPlaybackRate'
  | 'error'
  | 'pause'
  | 'paused'
  | 'play'
  | 'playbackRate'
  | 'preservesPitch'
  | 'readyState'
  | 'src'
  | 'volume'
> & {
  ontimeupdate: (() => void) | null;
  onplay: (() => void) | null;
  onpause: (() => void) | null;
  onended: (() => void) | null;
  onerror: (() => void) | null;
  addEventListener(que: 'loadedmetadata', hacer: () => void, opciones?: { once: boolean }): void;
};

/** Lo que dura y lo que ocupa, como mucho, cada tramo. */
const TRAMO_MS = 300_000;
const TRAMO_BYTES = 1_000_000;

/** Segundos antes del final en que se deja listo el tramo siguiente. */
const ANTES_S = 15;

interface Pieza {
  indice: number;
  audio: HTMLAudioElement;
  url: string;
}

export class AudioPorTramos implements AudioDeLectura {
  ontimeupdate: (() => void) | null = null;
  onplay: (() => void) | null = null;
  onpause: (() => void) | null = null;
  onended: (() => void) | null = null;
  onerror: (() => void) | null = null;
  readonly readyState = 4;

  #inicios: number[];
  #cortes: number[];
  #actual: Pieza;
  #siguiente: Pieza | null = null;
  #sonando = false;
  /** Adónde va mientras el tramo nuevo se abre. */
  #destino: number | null = null;
  #velocidad = 1;
  #volumen = 1;
  #tono = true;

  private constructor(
    private readonly opus: OpusLeido,
    puntos: number[]
  ) {
    this.#cortes = puntos;
    this.#inicios = puntos.map((p) => msDe(opus, p) / 1000);
    this.#actual = this.#abrir(0);
    this.#escuchar(this.#actual);
  }

  /** `null` si no es un Ogg Opus que se sepa partir. */
  static desde(datos: Uint8Array): AudioPorTramos | null {
    const opus = leerOpus(datos);
    if (!opus) return null;
    const porMs = datos.length / msDe(opus, opus.paquetes);
    return new AudioPorTramos(opus, cortes(opus, Math.min(TRAMO_MS, TRAMO_BYTES / porMs)));
  }

  get error() {
    return this.#actual.audio.error;
  }
  get paused() {
    return !this.#sonando;
  }

  get currentTime(): number {
    if (this.#destino !== null) return this.#destino;
    return (this.#inicios[this.#actual.indice] ?? 0) + this.#actual.audio.currentTime;
  }
  set currentTime(segundos: number) {
    let i = this.#inicios.length - 1;
    while (i > 0 && (this.#inicios[i] ?? 0) > segundos) i--;
    const dentro = Math.max(0, segundos - (this.#inicios[i] ?? 0));
    if (i === this.#actual.indice) {
      if (this.#destino !== null) this.#destino = segundos;
      else this.#actual.audio.currentTime = dentro;
      return;
    }
    this.#destino = segundos;
    this.#cambiar(this.#siguiente?.indice === i ? this.#siguiente : this.#abrir(i));
    this.#colocar(this.#actual);
    if (this.#sonando) void this.#actual.audio.play().catch(() => {});
  }

  get playbackRate() {
    return this.#velocidad;
  }
  set playbackRate(v: number) {
    this.#velocidad = v;
    this.#ajustar();
  }
  get defaultPlaybackRate() {
    return this.#velocidad;
  }
  set defaultPlaybackRate(v: number) {
    this.playbackRate = v;
  }
  get volume() {
    return this.#volumen;
  }
  set volume(v: number) {
    this.#volumen = v;
    this.#ajustar();
  }
  get preservesPitch() {
    return this.#tono;
  }
  set preservesPitch(v: boolean) {
    this.#tono = v;
    this.#ajustar();
  }

  /** Como en un `<audio>`, vaciar la dirección es soltarlo. */
  get src() {
    return this.#actual.url;
  }
  set src(v: string) {
    if (v) throw new Error('el origen no se cambia: se abre otro');
    this.#sonando = false;
    this.#soltar(this.#siguiente);
    this.#soltar(this.#actual);
    this.#siguiente = null;
  }

  async play(): Promise<void> {
    const empezaba = !this.#sonando;
    this.#sonando = true;
    try {
      await this.#actual.audio.play();
    } catch (causa) {
      this.#sonando = false;
      throw causa;
    }
    if (empezaba && this.#sonando) this.onplay?.();
  }

  pause(): void {
    if (!this.#sonando) return;
    this.#sonando = false;
    this.#actual.audio.pause();
    this.onpause?.();
  }

  /** Desde que existe sabe cuánto dura: no hay nada que esperar. */
  addEventListener(_que: 'loadedmetadata', hacer: () => void): void {
    queueMicrotask(hacer);
  }

  #abrir(indice: number): Pieza {
    const hasta = this.#cortes[indice + 1] ?? this.opus.paquetes;
    const partes = componer(this.opus, this.#cortes[indice] ?? 0, hasta) as BlobPart[];
    const url = URL.createObjectURL(new Blob(partes, { type: 'audio/ogg' }));
    const audio = new Audio();
    audio.preload = 'auto';
    this.#poner(audio);
    audio.src = url;
    return { indice, audio, url };
  }

  #poner(audio: HTMLAudioElement): void {
    audio.preservesPitch = this.#tono;
    audio.defaultPlaybackRate = this.#velocidad;
    audio.playbackRate = this.#velocidad;
    audio.volume = this.#volumen;
  }

  #ajustar(): void {
    this.#poner(this.#actual.audio);
    if (this.#siguiente) this.#poner(this.#siguiente.audio);
  }

  #cambiar(nueva: Pieza): void {
    const vieja = this.#actual;
    if (this.#siguiente && this.#siguiente !== nueva) this.#soltar(this.#siguiente);
    this.#siguiente = null;
    this.#actual = nueva;
    this.#soltar(vieja);
    this.#escuchar(nueva);
  }

  /** Hasta que sabe cuánto dura, el elemento no acepta otra posición. */
  #colocar(pieza: Pieza): void {
    const ir = () => {
      if (this.#actual !== pieza || this.#destino === null) return;
      pieza.audio.currentTime = Math.max(0, this.#destino - (this.#inicios[pieza.indice] ?? 0));
      this.#destino = null;
    };
    if (pieza.audio.readyState >= 1) ir();
    else pieza.audio.addEventListener('loadedmetadata', ir, { once: true });
  }

  #escuchar({ audio, indice }: Pieza): void {
    audio.ontimeupdate = () => {
      if (this.#destino !== null) return;
      const ultimo = indice + 1 >= this.#inicios.length;
      const falta = ultimo
        ? Number.POSITIVE_INFINITY
        : (this.#inicios[indice + 1] ?? 0) - this.currentTime;
      if (!this.#siguiente && falta < ANTES_S * this.#velocidad) {
        this.#siguiente = this.#abrir(indice + 1);
      }
      this.ontimeupdate?.();
    };
    audio.onended = () => {
      if (indice + 1 >= this.#inicios.length) {
        this.#sonando = false;
        this.onended?.();
        return;
      }
      this.#cambiar(this.#siguiente ?? this.#abrir(indice + 1));
      if (this.#sonando) void this.#actual.audio.play().catch(() => this.onerror?.());
    };
    audio.onerror = () => {
      this.#sonando = false;
      this.onerror?.();
    };
    // Lo que el sistema pausa por su cuenta también es una pausa; el final de un tramo, no.
    audio.onpause = () => {
      if (!audio.ended && this.#sonando) {
        this.#sonando = false;
        this.onpause?.();
      }
    };
  }

  #soltar(pieza: Pieza | null): void {
    if (!pieza) return;
    const { audio, url } = pieza;
    audio.ontimeupdate = null;
    audio.onended = null;
    audio.onerror = null;
    audio.onpause = null;
    audio.pause();
    audio.removeAttribute('src');
    URL.revokeObjectURL(url);
  }
}
