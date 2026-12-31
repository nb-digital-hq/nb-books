/**
 * Lo que suena cuando se escucha un audiolibro.
 *
 * Contrato: `docs/architecture/voice-services.md`, sección 5.3.
 *
 * Vive fuera de la vista: el audiolibro sigue sonando en la biblioteca, en Estudio
 * o leyendo otra cosa, y lo único que lo para es pararlo.
 */

import type { Audiobook, AudiobookChapter, AudiobookLine, BrowseItem } from '$lib/bindings';
import type { AudioDeLectura } from './audio-por-tramos';
import { enLaFrase, type Sueno, tramoEn, volumenAlDormir } from './audiolibro';
import { abrirAudio } from './preparado';

const comandos = () => import('$core/ipc/voz');

/** Frases que se piden de una vez: unos diez minutos de voz. */
const VENTANA = 150;
/** Audiolibros que se leen de una vez al buscar el de un libro. */
const POR_PAGINA = 200;
/** Cada cuánto se apunta por dónde se va, mientras suena. */
const APUNTAR_CADA_MS = 10_000;
const CLAVE_VELOCIDAD = 'nb-books:audiolibro-velocidad';

function velocidadGuardada(): number {
  try {
    const valor = Number(localStorage.getItem(CLAVE_VELOCIDAD));
    return valor >= 0.5 && valor <= 3 ? valor : 1;
  } catch {
    return 1;
  }
}

class ReproductorDeAudiolibro {
  /** Lo que está cargado, si hay algo. */
  libro = $state.raw<Audiobook | null>(null);
  /** La ficha del libro, para su título, su autor y su portada. */
  ficha = $state.raw<BrowseItem | null>(null);
  sonando = $state(false);
  cargando = $state(false);
  fallo = $state(false);
  /** Por dónde va, en milisegundos. */
  ms = $state(0);
  velocidad = $state(velocidadGuardada());
  /** Las frases de alrededor de lo que suena. */
  lineas = $state.raw<AudiobookLine[]>([]);
  sueno = $state<Sueno | null>(null);
  /** Cuánto falta para dormir, si hay temporizador. */
  quedaDeSueno = $state<number | null>(null);

  /** Qué parar cuando esto empieza a sonar: dos voces a la vez no se entienden. */
  alEmpezar: (() => void) | null = null;

  readonly linea = $derived.by(() => {
    const i = tramoEn(this.lineas, this.ms);
    return i < 0 ? null : (this.lineas[i] ?? null);
  });
  readonly indiceDeCapitulo = $derived(tramoEn(this.libro?.chapters ?? [], this.ms));
  readonly capitulo = $derived<AudiobookChapter | null>(
    this.libro?.chapters[this.indiceDeCapitulo] ?? null
  );

  private audio: AudioDeLectura | null = null;
  private fuente: string | null = null;
  private apuntado = 0;
  private pidiendo = false;
  private turno = 0;
  private dormirA = 0;
  private relojDeSueno: ReturnType<typeof setInterval> | null = null;

  /** Abre el audiolibro de un libro, del que solo se sabe su edición. */
  async abrirEdicion(editionId: string): Promise<boolean> {
    const { audiobooks } = await comandos();
    for (let desde = 0; ; desde += POR_PAGINA) {
      const { entries, books } = await audiobooks(POR_PAGINA, desde);
      const suyo = entries.find((e) => e.editionId === editionId && e.whole);
      if (suyo) {
        return this.abrir(suyo.sectionId, books.find((b) => b.editionId === editionId) ?? null);
      }
      if (entries.length < POR_PAGINA) return false;
    }
  }

  /** Abre un audiolibro donde se dejó y, si se pide, lo pone a sonar. */
  async abrir(seccion: string, ficha: BrowseItem | null, sonar = true): Promise<boolean> {
    if (this.libro?.sectionId === seccion && this.audio) {
      if (sonar) this.reproducir();
      return true;
    }
    this.cerrar();
    const mio = ++this.turno;
    this.cargando = true;
    this.fallo = false;
    try {
      const libro = await (await comandos()).audiobook(seccion);
      if (mio !== this.turno) return false;
      if (!libro) throw new Error('el audiolibro ya no está');
      const { audio, temporal } = await abrirAudio(libro.path);
      if (mio !== this.turno) {
        if (temporal) URL.revokeObjectURL(temporal);
        return false;
      }
      audio.preservesPitch = true;
      audio.playbackRate = this.velocidad;
      audio.defaultPlaybackRate = this.velocidad;
      audio.ontimeupdate = () => this.avanzar();
      audio.onplay = () => {
        this.sonando = true;
        this.alEmpezar?.();
        this.anunciar();
      };
      audio.onpause = () => {
        this.sonando = false;
        this.apuntar();
        this.anunciar();
      };
      audio.onended = () => {
        this.ms = libro.durationMs;
        this.sonando = false;
        this.apuntar();
        this.dormir(null);
      };
      audio.onerror = () => {
        this.fallo = true;
        this.sonando = false;
      };
      this.audio = audio;
      this.fuente = temporal;
      this.ficha = ficha;
      this.libro = libro;
      this.ms = libro.positionMs;
      this.apuntado = libro.positionMs;
      // Hasta que sabe cuánto dura, el elemento no acepta otra posición.
      if (audio.readyState >= 1) audio.currentTime = libro.positionMs / 1000;
      else {
        audio.addEventListener(
          'loadedmetadata',
          () => {
            audio.currentTime = this.ms / 1000;
          },
          { once: true }
        );
      }
      await this.traerLineas(libro.positionMs);
      this.mandosDelSistema();
      if (sonar) this.reproducir();
      return true;
    } catch {
      if (mio === this.turno) this.fallo = true;
      return false;
    } finally {
      if (mio === this.turno) this.cargando = false;
    }
  }

  reproducir(): void {
    const audio = this.audio;
    if (!audio) return;
    if (this.libro && this.ms >= this.libro.durationMs - 250) this.irA(0);
    void audio.play().catch(() => {
      // Pedir pausa justo al empezar también rechaza, y eso no es un fallo.
      if (audio === this.audio && audio.error) this.fallo = true;
    });
  }

  pausar(): void {
    this.audio?.pause();
  }

  alternar(): void {
    if (this.sonando) this.pausar();
    else this.reproducir();
  }

  /** Va a un instante sin cambiar si suena o no. */
  irA(ms: number): void {
    if (!this.audio || !this.libro) return;
    const destino = Math.min(Math.max(0, ms), this.libro.durationMs);
    this.audio.currentTime = destino / 1000;
    this.ms = destino;
    this.apuntar();
    this.seguirLineas();
  }

  saltar(segundos: number): void {
    this.irA(this.ms + segundos * 1000);
  }

  /**
   * El capítulo de antes o el de después. Volver, como en cualquier reproductor,
   * va primero al principio del que suena.
   */
  cambiarCapitulo(pasos: 1 | -1): void {
    const capitulos = this.libro?.chapters ?? [];
    const i = this.indiceDeCapitulo;
    const actual = capitulos[i];
    if (pasos < 0 && actual && this.ms - actual.startMs > 4000) {
      this.irA(actual.startMs);
      return;
    }
    const otro = capitulos[Math.max(0, i + pasos)];
    if (otro) this.irA(otro.startMs);
  }

  fijarVelocidad(valor: number): void {
    this.velocidad = valor;
    if (this.audio) {
      this.audio.playbackRate = valor;
      this.audio.defaultPlaybackRate = valor;
    }
    try {
      localStorage.setItem(CLAVE_VELOCIDAD, String(valor));
    } catch {
      // Sin almacenamiento la velocidad dura lo que la sesión.
    }
  }

  /** Pone el temporizador de sueño, lo cambia o lo quita. */
  dormir(modo: Sueno | null): void {
    if (this.relojDeSueno) clearInterval(this.relojDeSueno);
    this.relojDeSueno = null;
    this.sueno = modo;
    this.quedaDeSueno = null;
    if (this.audio) this.audio.volume = 1;
    if (!modo) return;
    if (modo.tipo === 'minutos') this.dormirA = Date.now() + modo.minutos * 60_000;
    // «Este capítulo» es el que suena ahora, no aquel al que se salte después.
    else this.dormirA = this.capitulo?.endMs ?? this.libro?.durationMs ?? 0;
    this.contarSueno();
    this.relojDeSueno = setInterval(() => this.contarSueno(), 500);
  }

  /** El `Locator` de lo que suena, para abrir el libro ahí. */
  get donde() {
    const marcas = this.libro?.marks ?? [];
    const i = tramoEn(marcas, this.ms);
    const marca = marcas[i < 0 ? marcas.length - 1 : i]?.locator;
    return marca ? enLaFrase(marca, this.linea) : null;
  }

  /** Suelta el audio y su dirección temporal, que si no se queda en memoria. */
  cerrar(): void {
    this.turno += 1;
    this.dormir(null);
    const audio = this.audio;
    if (audio) {
      this.apuntar();
      audio.ontimeupdate = null;
      audio.onpause = null;
      audio.onerror = null;
      audio.pause();
      audio.src = '';
    }
    if (this.fuente) URL.revokeObjectURL(this.fuente);
    this.audio = null;
    this.fuente = null;
    this.libro = null;
    this.ficha = null;
    this.lineas = [];
    this.sonando = false;
    this.cargando = false;
    this.fallo = false;
    this.ms = 0;
    if ('mediaSession' in navigator) navigator.mediaSession.metadata = null;
  }

  private avanzar(): void {
    if (!this.audio) return;
    this.ms = this.audio.currentTime * 1000;
    if (Math.abs(this.ms - this.apuntado) >= APUNTAR_CADA_MS) this.apuntar();
    this.seguirLineas();
  }

  private apuntar(): void {
    if (!this.libro) return;
    const ms = Math.round(this.ms);
    if (ms === this.apuntado) return;
    this.apuntado = ms;
    // Perder un apunte no estorba a quien escucha: el siguiente llega en segundos.
    const { sectionId } = this.libro;
    void comandos()
      .then(({ saveListening }) => saveListening(sectionId, ms))
      .catch(() => {});
  }

  private contarSueno(): void {
    const modo = this.sueno;
    if (!modo || !this.audio) return;
    const queda =
      modo.tipo === 'minutos'
        ? this.dormirA - Date.now()
        : (this.dormirA - this.ms) / this.velocidad;
    this.quedaDeSueno = Math.max(0, queda);
    if (queda <= 0) {
      this.pausar();
      this.dormir(null);
      return;
    }
    this.audio.volume = volumenAlDormir(queda);
  }

  /** Pide más frases al salirse de la ventana o al acercarse a su final. */
  private seguirLineas(): void {
    if (!this.libro || this.libro.lines === 0 || this.pidiendo) return;
    const primera = this.lineas[0];
    const casi = this.lineas[Math.max(0, this.lineas.length - 25)];
    const ultima = this.lineas[this.lineas.length - 1];
    const quedan = (ultima?.ordinal ?? -1) + 1 < this.libro.lines;
    const fuera = !primera || !casi || this.ms < primera.startMs;
    if (fuera || (quedan && this.ms >= casi.startMs)) void this.traerLineas(this.ms);
  }

  private async traerLineas(ms: number): Promise<void> {
    const libro = this.libro;
    if (!libro || libro.lines === 0) return;
    this.pidiendo = true;
    try {
      const lineas = await (await comandos()).audiobookLines(
        libro.sectionId,
        Math.round(ms),
        VENTANA
      );
      if (this.libro === libro) this.lineas = lineas;
    } catch {
      // Sin las frases sigue sonando, que es lo que se vino a hacer.
    } finally {
      this.pidiendo = false;
    }
  }

  private anunciar(): void {
    if (!('mediaSession' in navigator)) return;
    navigator.mediaSession.playbackState = this.sonando ? 'playing' : 'paused';
  }

  /** Las teclas multimedia y los mandos del escritorio. */
  private mandosDelSistema(): void {
    if (!('mediaSession' in navigator) || !this.libro) return;
    const sesion = navigator.mediaSession;
    sesion.metadata = new MediaMetadata({
      title: this.ficha?.title ?? this.libro.title,
      artist: this.ficha?.authors ?? '',
      album: this.libro.whole ? '' : this.libro.title
    });
    const mandos: [MediaSessionAction, () => void][] = [
      ['play', () => this.reproducir()],
      ['pause', () => this.pausar()],
      ['seekbackward', () => this.saltar(-15)],
      ['seekforward', () => this.saltar(30)],
      ['previoustrack', () => this.cambiarCapitulo(-1)],
      ['nexttrack', () => this.cambiarCapitulo(1)]
    ];
    for (const [accion, hacer] of mandos) {
      try {
        sesion.setActionHandler(accion, hacer);
      } catch {
        // Un motor que no conoce una acción lanza: se queda sin esa y ya está.
      }
    }
  }
}

/** Uno para toda la aplicación: solo suena un audiolibro a la vez. */
export const audiolibro = new ReproductorDeAudiolibro();
