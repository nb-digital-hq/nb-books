/**
 * El narrador: la voz de la aplicación, que es **una sola**.
 *
 * # Por qué un singleton y no un narrador por lector
 *
 * Porque hay una salida de audio. Con la vista dividida hay dos lectores, pero
 * no hay dos voces: narrar los dos documentos a la vez no se entiende, y dejar
 * que cada mitad tenga su narrador obligaría a inventar quién calla a quién. Con
 * uno, empezar a narrar en una mitad para la otra, que es lo que ocurre en
 * cualquier reproductor y lo que el usuario espera.
 *
 * # Qué pone cada parte
 *
 * * La máquina de `narracion.ts` decide **qué pasa**: es pura y se prueba sin
 *   navegador.
 * * El proveedor de `contrato.ts` hace que suene.
 * * Este archivo es el pegamento, y no toma ninguna decisión propia: si algo se
 *   decide aquí, está en el sitio equivocado.
 *
 * Contrato: `docs/architecture/voice-services.md`.
 */

import type { Locator } from '$lib/bindings';

import type { DeclaracionDeVoz, ProveedorDeVoz, VozDisponible } from './contrato';
import { elegirVoz as deducirVoz, idiomaBase, leerElegidos } from './eleccion';
import { frasesDe } from './frases';
import {
  ajustar,
  alternar,
  avanzar,
  type BloqueNarrable,
  type EfectoDeVoz,
  type EstadoDeNarracion,
  empezar,
  narracionInicial,
  parar,
  type TransicionDeVoz,
  terminarTramo
} from './narracion';
import { VozDelRuntime } from './runtime';
import { VozDelSistema } from './sistema';

/** Un proveedor que tiene que preguntarle al runtime qué hay antes de declararlo. */
type VozQueSePrepara = ProveedorDeVoz & { preparar(): Promise<DeclaracionDeVoz> };

/**
 * El proveedor que no sale del dispositivo.
 *
 * Se guarda aparte del que está en uso porque se vuelve a él: apagar la voz
 * remota en Ajustes tiene que devolver la local, y construir una nueva perdería
 * lo que ya hubiera averiguado sobre el sistema.
 */
let local: ProveedorDeVoz = new VozDelSistema();
let proveedor: ProveedorDeVoz = local;

/**
 * De dónde sale la voz: del sistema, de un locutor, del modelo neuronal, o de un
 * servicio. Los dos de en medio se calculan aquí y no mandan nada a ninguna parte.
 */
export type OrigenDeVoz = 'local' | 'announcer' | 'neural' | 'remote';

/** El que dice la preferencia `voice_provider`; lo desconocido es la del sistema. */
function origenGuardado(valor: string): OrigenDeVoz {
  return valor === 'announcer' || valor === 'neural' || valor === 'remote' ? valor : 'local';
}

/**
 * De qué origen es un proveedor ya construido.
 *
 * **Por lo que declara y no por su clase.** Las que no son del sistema viven en
 * módulos que se cargan al elegirlas, y comprobar `instanceof` aquí obligaría a
 * traerlos todos al arrancar solo para poder preguntar.
 */
function origenDe(proveedor: ProveedorDeVoz): OrigenDeVoz {
  const id = proveedor.declarar().id;
  if (id === 'nube') return 'remote';
  if (id === 'neuronal') return 'neural';
  if (id === 'locutores') return 'announcer';
  return 'local';
}

/**
 * Cuál está en uso, **sin ser estado reactivo**.
 *
 * Es lo mismo que dice `declaracion.id`, y aun así se guarda aparte por un
 * motivo concreto: quien llama a `preferir` es un efecto que lee las
 * preferencias, y `preferir` escribe `declaracion`. Leerla ahí la convertiría en
 * dependencia del efecto que la escribe, y eso es un bucle —Svelte lo corta con
 * `effect_update_depth_exceeded`, que es exactamente lo que ocurrió—.
 */
let elegido: OrigenDeVoz = 'local';

/**
 * Si la última vez había servicio configurado. Tampoco es reactivo, y por el
 * mismo motivo: se compara para decidir si hay que redeclarar, y redeclarar
 * escribe estado que el efecto que llama aquí acabaría leyendo.
 */
let habiaServicio = false;

let estado = $state<EstadoDeNarracion>(narracionInicial());

/**
 * El documento que se puede narrar ahora mismo.
 *
 * Lo registra el lector. No es `$state` porque nadie lo pinta: se lee al empezar
 * un tramo, y hacerlo reactivo obligaría a repintar el panel cada vez que la
 * superficie recalcula sus bloques, que es en cada página.
 */
/**
 * Lo que se manda a decir, **una frase por tramo**.
 *
 * La superficie entrega bloques —párrafos— y aquí se parten. Un párrafo entero
 * llega al sintetizador como un solo enunciado: lo dice de corrido, con una
 * única curva de entonación y sin las pausas que separan una idea de la
 * siguiente, que es lo que se oía como "no vocaliza". Y como ninguna plataforma
 * deja cambiar la velocidad de un enunciado ya encolado, ajustarla obligaba a
 * repetir el párrafo desde el principio: con frases retrocede dos segundos.
 *
 * La máquina de narración no se entera: recorría una lista y sigue recorriendo
 * una lista. Lo único que cambia es de qué está hecha.
 */
let tramos: BloqueNarrable[] = [];
/**
 * A qué bloque del documento pertenece cada tramo.
 *
 * Hace falta para el resaltado: lo que se subraya en pantalla es el párrafo, no
 * la frase, y sin esta correspondencia el índice de la frase se habría tomado
 * por el del párrafo y se habría resaltado el que no era.
 */
let origenes: number[] = [];
/** Cada frase como está en la página, que es como se busca para señalarla. */
let escritas: string[] = [];
let locator: Locator | null = null;
/** Los bloques registrados y de qué capítulo son. */
let registrados: readonly BloqueNarrable[] | null = null;
let capitulo = '';
/** Pasa al capítulo siguiente. Devuelve si lo había. */
let alAcabar: (() => boolean) | null = null;
/** Se acabó uno y el siguiente está por llegar: la voz sigue en cuanto llegue. */
let esperando = false;

/** Documento registrado: cuándo hay que callar y qué lector es el dueño de la voz. */
let ultimoDocumento = $state('');

/**
 * Idioma del documento registrado y el de la interfaz: con qué se elige la voz.
 *
 * No son `$state` por lo mismo que `bloques`: nadie los pinta. Lo que se pinta
 * es la voz que sale de ellos.
 */
let idiomaDelDocumento: string | null = null;
let idiomaDeLaInterfaz = 'es';

/**
 * La voz que el usuario eligió y se guardó, si eligió alguna.
 *
 * Se guarda aparte de `estado.voz` porque son cosas distintas: `estado.voz` es
 * con cuál se está leyendo —deducida o elegida—, y esta es la decisión
 * deliberada, que gana a cualquier deducción y sobrevive a cambiar de libro.
 */
let vozGuardada: string | null = null;

/**
 * Qué locutor lee cada idioma. Con ellos la decisión es por idioma y no una sola: quien
 * eligió a alguien para sus libros en español no lo quiere leyendo los ingleses.
 */
let locutorDeCadaIdioma: Readonly<Record<string, string>> = {};

/** El idioma en el que se lee: el del documento o, si no lo dice, el de la interfaz. */
const lenguaDeLectura = (): string => idiomaBase(idiomaDelDocumento ?? idiomaDeLaInterfaz);

/**
 * Recalcula con qué voz se lee.
 *
 * Se llama al cambiar de documento, al llegar el catálogo del sintetizador y al
 * cargar las preferencias, que son los tres momentos en que cambia alguno de los
 * datos con los que se elige. Sin esto, la voz se quedaba en la que hubiera, y
 * "la que hubiera" era la primera del catálogo: afrikáans.
 */
function ponerLaVozQueToca(): void {
  const elegida = deducirVoz(voces, {
    documento: idiomaDelDocumento,
    interfaz: idiomaDeLaInterfaz,
    guardada:
      elegido === 'announcer' ? (locutorDeCadaIdioma[lenguaDeLectura()] ?? null) : vozGuardada
  });
  if (elegida && elegida !== estado.voz) estado = { ...estado, voz: elegida };
}

/**
 * La declaración se calcula una vez y se guarda.
 *
 * `getVoices()` de algunas plataformas devuelve la lista vacía en la primera
 * llamada y se llena después, así que se recalcula cuando el sistema avisa de
 * que ya las tiene. Sin eso, abrir el panel demasiado pronto declaraba "no hay
 * voces" en un equipo que sí las tiene.
 */
let declaracion = $state<DeclaracionDeVoz>(proveedor.declarar());
let voces = $state<VozDisponible[]>(proveedor.voces());

function releer(): void {
  declaracion = proveedor.declarar();
  voces = proveedor.voces();
  ponerLaVozQueToca();
}

// `voiceschanged` es el aviso del propio navegador. Se registra una vez, al
// importar el módulo, porque el catálogo de voces es del sistema y no de
// ninguna pantalla.
const sintesis = (globalThis as { speechSynthesis?: SpeechSynthesis }).speechSynthesis;
sintesis?.addEventListener?.('voiceschanged', releer);

/**
 * Si el webview no tiene voz, se le pide al runtime.
 *
 * En Linux esto no es el caso raro: es el caso. WebKitGTK declara la
 * característica de síntesis activada y `window.speechSynthesis` llega
 * indefinido de todos modos, así que sin esto la lectura en voz alta no existe
 * en el escritorio donde más falta hace.
 *
 * Se intenta una sola vez y en segundo plano: preguntar al runtime tarda lo que
 * tarda lanzar un proceso, y bloquear el arranque de la aplicación por saber si
 * hay voz sería cobrar el precio a quien nunca la va a usar.
 */
async function buscarVozEnElRuntime(): Promise<void> {
  if (declaracion.disponible) return;

  const delRuntime = new VozDelRuntime();
  const suya = await delRuntime.preparar();
  // Si el runtime tampoco puede, se conserva el motivo del webview: el primero
  // es el que explica por qué no hay voz en esta ventana.
  if (!suya.disponible) return;

  local = delRuntime;
  // Solo se adopta si no hay ya una voz remota en uso: quien la eligió lo hizo
  // a propósito, y sustituirla por la del sistema porque el runtime terminó de
  // arrancar sería deshacer una decisión del usuario.
  if (elegido === 'local') proveedor = delRuntime;
  releer();
}

void buscarVozEnElRuntime();

function ejecutar(efecto: EfectoDeVoz | undefined): void {
  if (!efecto) return;

  switch (efecto.tipo) {
    case 'hablar':
      proveedor.hablar(
        efecto.tramo,
        { voz: estado.voz, velocidad: estado.velocidad },
        {
          alAvanzar: (marca) => {
            estado = avanzar(estado, marca);
          },
          alTerminarTramo: (bloque) => {
            const sigue = terminarTramo(estado, bloque, tramos, locator ?? efecto.tramo.locator);
            // Un libro no se calla al final de cada capítulo.
            if (sigue.estado.estado === 'parada' && alAcabar?.()) esperar();
            else aplicar(sigue);
          },
          alFallar: (motivo) => {
            // Que la interrumpan es lo que pasa al parar: no es un fallo y no
            // puede dejar el estado en "hablando" cuando ya no suena nada.
            if (motivo === 'interrumpida') return;
            estado = { ...estado, estado: 'parada', bloque: -1, marca: null };
          }
        }
      );
      // Se pide el siguiente mientras suena este. Sin esto, con una voz de un
      // servicio el hueco entre frases dura lo que tarda en generarse la
      // siguiente, que es casi lo que dura la frase.
      if (efecto.siguiente) {
        proveedor.adelantar?.(efecto.siguiente, {
          voz: estado.voz,
          velocidad: estado.velocidad
        });
      }
      return;
    case 'pausar':
      proveedor.pausar();
      return;
    case 'reanudar':
      proveedor.reanudar();
      return;
    case 'parar':
      proveedor.parar();
  }
}

/**
 * Pone una voz de este equipo recién traída, si sigue siendo la elegida.
 *
 * Preguntar al runtime tarda, así que se declara lo que hay ahora y se vuelve a declarar
 * cuando conteste; esperar aquí dejaría el panel de voz en blanco mientras tanto.
 */
async function adoptar(origen: OrigenDeVoz, nueva: VozQueSePrepara): Promise<void> {
  if (elegido !== origen) return;
  proveedor = nueva;
  releer();
  await nueva.preparar();
  if (proveedor === nueva) releer();
}

/**
 * Pone en uso el proveedor que corresponda, y calla lo que estuviera sonando.
 *
 * Callar antes de sustituir no es una precaución: quien sabe parar es el
 * proveedor que empezó, así que cambiarlo sin callarlo deja lo que suena sonando
 * y sin nadie que pueda detenerlo.
 *
 * Nada de esto se hace si no ha cambiado nada, y ese es el detalle que importa:
 * a esta función la llama un efecto que lee las preferencias, y redeclarar
 * escribe estado que ese mismo efecto acaba leyendo. Hacerlo en cada pasada es
 * un bucle, y Svelte lo corta con `effect_update_depth_exceeded` llevándose por
 * delante la reactividad de la pantalla entera: el síntoma no es un aviso en la
 * consola, es que Ajustes deja de responder.
 */
function ponerElProveedor(quiere: OrigenDeVoz, hayServicio: boolean): void {
  const puedeNube = quiere === 'remote' && hayServicio;

  if (quiere !== elegido) {
    if (estado.estado !== 'parada') aplicar(parar(estado));
    switch (quiere) {
      case 'remote': {
        // Igual que la neuronal: su módulo se trae al elegirla.
        void import('./nube').then(({ VozEnLaNube }) => {
          if (elegido !== 'remote') return;
          const nube = new VozEnLaNube();
          nube.preparar(puedeNube);
          proveedor = nube;
          releer();
        });
        break;
      }
      case 'neural': {
        // El módulo de la voz neuronal se trae **al elegirla**: quien nunca la
        // usa no paga sus kilobytes en el arranque, que tiene presupuesto.
        void import('./neuronal').then(({ VozNeuronalLocal }) =>
          adoptar('neural', new VozNeuronalLocal())
        );
        break;
      }
      case 'announcer': {
        void import('./locutores').then(({ VozDeLocutores }) =>
          adoptar('announcer', new VozDeLocutores())
        );
        break;
      }
      default:
        proveedor = local;
    }
    elegido = quiere;
    habiaServicio = puedeNube;
    releer();
    return;
  }

  // Sigue siendo la nube y solo cambió si hay servicio, que es lo que pasa al
  // escribir el anfitrión en Ajustes: se redeclara sin callar nada.
  if (quiere === 'remote' && puedeNube !== habiaServicio && origenDe(proveedor) === 'remote') {
    void import('./nube').then(({ VozEnLaNube }) => {
      if (proveedor instanceof VozEnLaNube) proveedor.preparar(puedeNube);
      habiaServicio = puedeNube;
      releer();
    });
  }
}

/** Mientras llega el capítulo siguiente no hay frase que señalar. */
function esperar(): void {
  esperando = true;
  tramos = [];
  origenes = [];
  escritas = [];
  estado = { ...estado, estado: 'hablando', marca: null };
}

/** Empieza a leer el capítulo recién llegado, o lo pasa si no tiene nada que decir. */
function seguirAqui(posicion: Locator): void {
  if (tramos.length === 0 && alAcabar?.()) {
    esperar();
    return;
  }
  esperando = false;
  aplicar(empezar(estado, tramos, 0, posicion));
}

/** Otra voz u otra velocidad: repite la frase, salvo que no haya ninguna todavía. */
function cambiar(cambio: Parameters<typeof ajustar>[1], posicion: Locator): void {
  if (esperando) estado = { ...estado, ...cambio };
  else aplicar(ajustar(estado, cambio, tramos, posicion));
}

function aplicar(transicion: TransicionDeVoz): void {
  estado = transicion.estado;
  ejecutar(transicion.efecto);
}

/** El narrador, tal y como lo usan el lector y el panel. */
export const narrador = {
  get declaracion(): DeclaracionDeVoz {
    return declaracion;
  },
  get voces(): VozDisponible[] {
    return voces;
  },
  get estado(): EstadoDeNarracion {
    return estado;
  },
  /** La frase que se dice o en la que se quedó, o vacío. */
  get frase(): string {
    return estado.bloque < 0 ? '' : (escritas[estado.bloque] ?? '');
  },
  /**
   * El párrafo de esa frase, que es lo que el lector señala, o `-1` si no suena nada.
   * `estado.bloque` cuenta frases: usarlo como párrafo señala uno que aún no toca.
   */
  get parrafo(): number {
    return estado.estado === 'parada' ? -1 : (origenes[estado.bloque] ?? -1);
  },

  /**
   * Si un bloque del documento registrado se está diciendo ahora.
   *
   * Se traduce del tramo al bloque: la voz avanza por frases y el resaltado va
   * por párrafos, que es la unidad que se ve.
   */
  narrando(bloque: number): boolean {
    if (estado.estado === 'parada' || estado.bloque < 0) return false;
    return origenes[estado.bloque] === bloque;
  },

  /**
   * El lector dice qué hay para narrar.
   *
   * Cambiar de documento **para la voz**: seguir narrando los bloques del
   * anterior diría en voz alta un texto que ya no está en la pantalla. Cambiar de
   * capítulo mientras habla, no: sigue por el principio del que se abre.
   */
  registrar(
    nuevos: readonly BloqueNarrable[],
    posicion: Locator,
    documento: string,
    idioma?: string | null,
    opciones: { corridos?: boolean; alAcabar?: () => boolean } = {}
  ): void {
    alAcabar = opciones.alAcabar ?? null;
    if (documento !== ultimoDocumento) {
      ultimoDocumento = documento;
      if (estado.estado !== 'parada') aplicar(parar(estado));
      esperando = false;
      registrados = null;
      // El idioma se relee al cambiar de libro, que es cuando puede cambiar, y
      // con él la voz: leer una novela en portugués con la voz del libro
      // anterior es el mismo defecto que leerla con la primera de la lista.
      idiomaDelDocumento = idioma ?? null;
      ponerLaVozQueToca();
    }

    locator = posicion;
    // El capítulo se abre en dos pasos, primero dónde y luego su texto: hasta que llega
    // el texto, los bloques son todavía los del anterior.
    if (nuevos === registrados) return;
    // Las páginas de un PDF comparten recurso: lo que cambia de una a otra es la página.
    const sitio = `${posicion.href}|${posicion.locations.position ?? ''}`;
    const otro = registrados !== null && sitio !== capitulo;
    registrados = nuevos;
    capitulo = sitio;

    // Se parte aquí y no en la superficie: partir en frases es una decisión de
    // cómo suena la voz, no de cómo se pinta el texto.
    const frases = frasesDe(
      nuevos,
      idiomaDelDocumento ?? idiomaDeLaInterfaz,
      opciones.corridos === true
    );
    tramos = frases.map((f) => ({ texto: f.dicha }));
    origenes = frases.map((f) => f.bloque);
    escritas = frases.map((f) => f.escrita);
    if (!otro || estado.estado === 'parada') return;
    if (estado.estado === 'hablando') {
      seguirAqui(posicion);
      return;
    }
    // En pausa se queda callada: al darle, empieza por lo que se mire.
    esperando = false;
    aplicar(parar(estado));
  },

  /**
   * La aplicación dice en qué idioma está la interfaz y qué voz hay guardada.
   *
   * Va por aquí y no se lee de las preferencias desde dentro porque este módulo
   * no habla con el runtime: quien carga las preferencias es la aplicación, y
   * este archivo es pegamento sin decisiones propias.
   */
  preferir(opciones: {
    interfaz?: string;
    guardada?: string | null;
    /** Qué locutor lee cada idioma: la preferencia `announcer_voices` sin leer. */
    locutores?: string;
    /** De dónde sale la voz: la preferencia `voice_provider` sin leer. */
    proveedor?: string;
    /** Si hay servicio de síntesis configurado. */
    hayServicio?: boolean;
  }): void {
    if (opciones.interfaz) idiomaDeLaInterfaz = opciones.interfaz;
    if (opciones.guardada !== undefined) vozGuardada = opciones.guardada;
    if (opciones.locutores !== undefined) {
      locutorDeCadaIdioma = leerElegidos(opciones.locutores);
    }

    if (opciones.proveedor !== undefined || opciones.hayServicio !== undefined) {
      ponerElProveedor(
        opciones.proveedor === undefined ? elegido : origenGuardado(opciones.proveedor),
        opciones.hayServicio === true
      );
    }

    ponerLaVozQueToca();
  },

  /** De qué documento es lo que se dice. */
  get documento(): string {
    return ultimoDocumento;
  },

  /** Empieza, pausa o reanuda. Es lo que hacen la tecla y el botón. */
  alternar(desde = 0): void {
    if (!locator) return;
    // `desde` es un bloque del documento; la máquina avanza por tramos. Se
    // empieza en la primera frase de ese bloque.
    const primerTramo = origenes.indexOf(desde);
    const arranque = estado.bloque >= 0 ? estado.bloque : Math.max(0, primerTramo);
    aplicar(alternar(estado, tramos, arranque, locator));
  },

  parar(): void {
    esperando = false;
    aplicar(parar(estado));
  },

  /** Qué locutor lee cada idioma, para guardarlo tras elegir uno. */
  get locutores(): string {
    return JSON.stringify(locutorDeCadaIdioma);
  },

  /** Vuelve a mirar qué voces hay: se instaló, se quitó o se midió alguna. */
  async repasar(): Promise<void> {
    const actual = proveedor as Partial<VozQueSePrepara>;
    if (elegido !== 'neural' && elegido !== 'announcer') return;
    await actual.preparar?.();
    if (proveedor === actual) releer();
  },

  elegirVoz(id: string): void {
    // Elegir es una decisión deliberada: gana a la deducción y sobrevive a
    // cambiar de libro. Guardarla en el disco es de quien llama.
    if (elegido === 'announcer') {
      locutorDeCadaIdioma = { ...locutorDeCadaIdioma, [lenguaDeLectura()]: id };
    } else {
      vozGuardada = id;
    }
    if (!locator) {
      estado = { ...estado, voz: id };
      return;
    }
    cambiar({ voz: id }, locator);
  },

  cambiarVelocidad(valor: number): void {
    if (!locator) return;
    cambiar({ velocidad: valor }, locator);
  },

  /** Salta al fragmento anterior o siguiente cuando hay tramos cargados. */
  saltarTramo(delta: number): void {
    if (!locator || tramos.length === 0) return;
    const base = estado.bloque >= 0 ? estado.bloque : 0;
    const destino = Math.max(0, Math.min(tramos.length - 1, base + delta));
    aplicar(empezar(estado, tramos, destino, locator));
  },

  /** Sustituye el proveedor. Es por donde entrará el motor neuronal. */
  usarProveedor(nuevo: ProveedorDeVoz): void {
    if (estado.estado !== 'parada') aplicar(parar(estado));
    proveedor = nuevo;
    elegido = origenDe(nuevo);
    releer();
  }
};
