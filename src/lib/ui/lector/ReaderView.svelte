<!--
  @component
  La vista de lector: el documento abierto, sus controles y sus paneles.

  Contrato: docs/architecture/reader-contracts.md y
  ui-components.md..

  Tres cosas que este componente **no** hace, y son las que hacen comprobable su
  criterio de aceptación:

  1. **No decide qué controles existen.** Recorre `comandosDisponibles`, que
     los deriva de las capacidades que declara el proveedor. Un control que un
     formato no soporta se omite, no se atenúa: un botón en gris es una promesa
     a medias, el usuario lo ve, lo intenta y no pasa nada.
  2. **No interpreta teclas.** Se las pasa a `comandoParaTecla`, que es pura, y
     aplica lo que devuelve. Por eso el flujo completo por teclado se prueba en
     `teclado.test.ts` sin navegador.
  3. **No guarda el estado de lectura.** Vive fuera, en la máquina de `estado.ts`,
     que es lo que permite que entrar y salir de la lectura inmersiva no pierda
     la posición.
-->
<script lang="ts">
  import { fondoFiltrado } from './fondo';
  import { ponerMarcador } from './marcador';
  import { tituloDeEntrada } from './titulosPagina';
  import { MODOS as MODOS_DE_LECTURA, modoPorNombre, siguienteModo } from './modos';
  import { codigoDeError, idioma, mensajeDeError, textos } from '$lib/i18n';
  import { TEXTOS_DE_PANELES } from '$lib/i18n/locales/paneles';
  import { TEXTOS_DEL_LECTOR } from '$lib/i18n/locales/lector';
  import { ETIQUETAS_DE_COMANDOS } from '$lib/i18n/locales/comandos';
  import { readingPace } from '$core/ipc/lector';
  import { mobileReleaseControl, readerPublishState } from '$core/ipc/movil';
  import type { AudioMark, ReadingPace } from '$lib/bindings';
  import { arrastrable } from '../narrador/arrastre';
  import { leerEscenario } from '../narrador/aspecto';
  import { queda } from './ritmo';
  import {
    type DatosDePosicion,
    detalleDePosicion,
    type EtiquetasDePosicion
  } from './detalle-de-posicion';
  import { textoDeQueda } from './texto-de-ritmo';
  import { narrador } from '$lib/voz';
  import type { ReproductorDePreparado } from '$lib/voz/reproductor.svelte';
  import { tick, untrack } from 'svelte';

  import type {
    RemoteOrder,
    Locator,
    OutlineEntry,
    PageSize,
    Rendered,
    SessionInfo,
    TextLayer
  } from '$lib/bindings';

  import {
    createAnnotation,
    locatorForSelection,
    type LookupOutcome,
    lookupSelection,
    pageSize,
    renderDocument,
    saveProgress,
    setFullscreen,
    textLayer
  } from '$core/ipc';
  import Button from '../Button.svelte';
  import Icon from '../Icon.svelte';
  import IconButton from '../IconButton.svelte';
  import { notificar } from '../avisos.svelte';

  import {
    atajoLegible,
    barraDelLector,
    type Comando,
    comandoParaTecla,
    comandosDisponibles,
    COMANDOS,
    type IdDeComando,
    pulsacionDe,
    type PanelDelLector,
    type Pulsacion
  } from './comandos';
  import {
    anuncioDePosicion,
    hayPosicion,
    indiceDeEntrada,
    indicePlano,
    mismoSitio,
    posicionDe
  } from './posicion';
  import {
    anotacionesDelCapitulo,
    desplazamientoDe,
    marcadoresDelCapitulo,
    paginaMarcada,
    tintaDelCapitulo,
    type InformeDeMarcas
  } from './proyeccion';
  import {
    aplicar,
    type Bloque,
    antesDeLaCita,
    citaSeleccionada,
    seleccionarLibre,
    type Efecto,
    estadoInicial,
    redactar,
    seleccion,
    zonasVisibles
  } from './estado';
  import { sinAncla } from './capitulo';
  import { type EstadoDeConsulta, terminoInicial } from './consulta';
  import { COMPOSICION_POR_DEFECTO, type Composicion, cuerpoSiguiente } from './libro';
  import ReadingSurface from './ReadingSurface.svelte';
  import { avisarQueElLectorPinta } from '../vistas/significado.svelte';

  interface Props {
    /** Lo que devolvió abrir el documento. Es de donde sale todo lo demás. */
    sesion: SessionInfo;
    composicion?: Composicion;

    /**
     * Las anotaciones del documento, tal y como las da el runtime.
     *
     * Llegan de fuera porque el panel ya las tiene: pedirlas otra vez aquí daría
     * dos listas del mismo dato que se desincronizarían al anotar.
     */
    anotaciones?: readonly OutlineEntry[];
    /** Se avisa al señalar una marca en el texto. */
    alSenalarMarca?: (id: string) => void;
    /** Se avisa de qué marcas se pudieron pintar en el capítulo y cuáles no. */
    alColocarMarcas?: (informe: InformeDeMarcas) => void;
    /** Se avisa cuando cambia lo que la carcasa tiene que saber. */
    alCambiarModo?: (estado: { inmersivo: boolean; panel: PanelDelLector | null }) => void;
    /** Se avisa al crear una anotación, para que el panel se entere. */
    alAnotar?: () => void;
    /**
     * Lo que pide un comando cuya consecuencia no es de este lector.
     *
     * La división la gobierna la carcasa —cada mitad es un lector entero, y
     * meterla aquí obligaría a que un lector supiera del otro—, así que estos
     * cuatro comandos se **cuentan** en lugar de aplicarse. Antes no se
     * contaban a nadie: la tecla `D` y su botón existían, no hacían nada, y la
     * vista dividida no se podía abrir por ningún camino.
     */
    alDividir?: () => void;
    alCambiarMitad?: () => void;
    /**
     * Cambia un ajuste del libro desde el mando del teléfono: el modo o el
     * tamaño de letra, que son de la carcasa y no del lector.
     */
    alComponer?: (campo: 'modo' | 'cuerpo', valor: string | number) => void;
    /** Ajusta el reparto entre las mitades desde el mando. */
    alRepartir?: (pasos: 1 | -1) => void;
    /**
     * Si esta mitad recibe los comandos del teclado.
     *
     * Los dos lectores escuchan en `window`, así que sin esto una pulsación
     * llegaría a los dos y bajar el cursor movería las dos mitades a la vez.
     * Quién manda lo decide `division.foco`, que vive en la carcasa.
     */
    activo?: boolean;
    /** Si ya hay dos columnas de lectura. */
    dividido?: boolean;
    /** Si la ventana da para dos columnas de lectura. */
    cabeDividir?: boolean;
    /**
     * Si hay quien genere las funciones de estudio. Sin eso, estudiar no
     * tiene botón ni tecla.
     */
    hayIa?: boolean;
    /**
     * Se avisa de lo que el panel de consulta tiene que enseñar.
     *
     * La consulta la hace esta vista y no la carcasa porque aquí está la sesión
     * —qué edición es y por dónde va—, y sin eso el runtime no podría apuntar la
     * palabra en el vocabulario. Pintarla es de la carcasa, que es quien monta
     * los paneles.
     */
    alConsultar?: (consulta: EstadoDeConsulta) => void;
    /**
     * Palabra que el panel pide consultar, cuando la elige quien lee.
     *
     * Entra por propiedad y no por una llamada por el mismo motivo que
     * `objetivo`: los paneles los monta la carcasa, así que no tienen forma de
     * hablar con esta vista. Cambiar este valor consulta; volver a ponerlo a
     * nulo, no.
     */
    palabraPedida?: string | null;
    /** El párrafo del que salió la palabra pedida, que viaja como contexto. */
    seleccionConsultada?: string;
    /**
     * Destino al que saltar, cuando el salto lo pide un panel.
     *
     * Entra por aquí y no por una llamada porque los paneles los monta la
     * carcasa —son su zona `complementary`— y esta vista es quien sabe mover la
     * lectura. Cambiar este valor mueve; volver a ponerlo a nulo, no.
     */
    /** Solicitado cuando el comando salir ya no tiene nada interno que cerrar. */
    alSalir?: () => void;
    objetivo?: Locator | null;
    /**
     * Por dónde se iba la última vez que esta vista estuvo montada.
     *
     * El lector no se cierra al ir a otro destino, pero la vista sí se desmonta,
     * y antes al volver empezaba en `sesion.locator`, que es dónde
     * estaba el libro **al abrirlo**: quien leía tres capítulos, miraba la
     * biblioteca y volvía, aparecía en el primero. La sesión del runtime sabía
     * dónde estaba y la vista no. Se lee solo al montar.
     */
    desde?: Locator | null;
    /** Cada vez que la lectura se mueve, con el Locator al que llegó. */
    alMoverse?: (locator: Locator) => void;
    /** Resumen legible de la posición actual para la barra inferior de lectura. */
    alCambiarPosicion?: (resumen: {
      capitulo: string | null;
      porcentaje: number | null;
      /** Cifras de la posición; la barra las compone en el idioma vigente. */
      datos: DatosDePosicion;
      /**
       * Compone la línea con las etiquetas que se le pasen: la barra la llama con
       * los textos vigentes y se traduce al cambiar de idioma. Viaja con el lector,
       * que se carga a demanda, para no sumar al arranque.
       */
      componer: (datos: DatosDePosicion, t: EtiquetasDePosicion) => string | null;
    }) => void;
    /**
     * Por dónde va un audio que se sigue con el texto -lo preparado, o la
     * narración del propio libro-, o nulo. Se resalta su bloque como el de la voz.
     */
    sonandoEn?: Locator | null;
    /** Lo que suena ese audio, para el narrador en pantalla. */
    audio?: ReproductorDePreparado | null;
    /** El narrador en pantalla, tal como se guarda. */
    escenario?: string;
    alCambiarEscenario?: (nuevo: string) => void;
    /** Textos. Se traducen. */
    etiquetas?: Readonly<Record<string, string>>;
    /**
     * El nombre del teléfono que maneja este lector con Leer en el PC, o nulo.
     * Se dice siempre: un lector que se mueve solo sin explicación se lee como
     * una avería.
     */
    controladoDesde?: string | null;
    /** Si la carcasa ya muestra la barra horizontal inferior con progreso y acciones. */
    conBarraInferior?: boolean;
  }

  let {
    sesion,
    composicion = COMPOSICION_POR_DEFECTO,
    anotaciones = [],
    alSenalarMarca,
    alColocarMarcas,
    alCambiarModo,
    alAnotar,
    alDividir,
    alCambiarMitad,
    alComponer,
    alRepartir,
    alSalir,
    activo = true,
    dividido = false,
    cabeDividir = true,
    hayIa = false,
    alConsultar,
    palabraPedida = null,
    seleccionConsultada = '',
    objetivo = null,
    desde = null,
    alMoverse,
    alCambiarPosicion,
    sonandoEn = null,
    audio = null,
    escenario = '',
    alCambiarEscenario,
    etiquetas,
    controladoDesde = null,
    conBarraInferior = false
  }: Props = $props();

  // El diccionario del idioma en uso, con las anulaciones de quien monta el
  // componente encima. `$derived` y no una constante: cambiar de idioma tiene
  // que repintar, y una constante capturaría el diccionario de un solo momento.
  const t = $derived({ ...textos().lector, ...etiquetas } as Record<string, string>);

  // Las etiquetas de los comandos van en su propio grupo, con la clave puesta
  // en el identificador del comando: el registro declara qué hace cada tecla,
  // no cómo se dice en cada idioma.
  const nombres = $derived(ETIQUETAS_DE_COMANDOS[idioma()] as Record<string, string>);
  const nombreDelComando = (id: string): string => nombres[id] ?? id;
  // Los avisos son de la aplicación entera y no de esta vista, así que no
  // admiten anulación por `etiquetas`: un lector montado en una prueba con otros
  // nombres sigue confirmando lo mismo que el de verdad.
  const avisos = () => textos().avisos;
  const texto = (clave: string): string => t[clave] ?? clave;

  function sesionInicial() {
    return desde ?? sesion.locator;
  }

  // Se inicializa vacío y lo llena el efecto de abajo con la sesión: leer
  // `sesion` aquí capturaría solo su primer valor, y abrir otro documento
  // dejaría la posición del anterior.
  let estado = $state(estadoInicial(sesionInicial()));
  let contenido = $state.raw<Rendered | null>(null);
  let tamano = $state<PageSize | null>(null);
  let capa = $state<TextLayer | null>(null);
  let fallo = $state<string | null>(null);
  let campoDeNota: HTMLTextAreaElement | undefined = $state();
  let cajaDeNota: HTMLElement | undefined = $state();
  let superficie: ReturnType<typeof ReadingSurface> | undefined = $state();
  let direccionPase = $state<1 | -1 | null>(null);

  const controles = $derived(comandosDisponibles(sesion.capabilities));

  /**
   * La frase que dice qué trae el capítulo y no se muestra, o nula si no trae nada.
   *
   * Las clases las da el runtime y los nombres el diccionario; se unen con
   * `Intl.ListFormat` para que "vídeo, audio y un formulario" salga como se dice
   * en cada idioma y no con comas escritas a mano.
   */
  const omitido = $derived.by(() => {
    const clases = contenido?.kind === 'markup' ? (contenido.omitted ?? []) : [];
    if (clases.length === 0) return null;
    const diferidos = TEXTOS_DEL_LECTOR[idioma()] as Record<string, string>;
    const nombres = clases.map(
      (c) => diferidos[`omitido${c.charAt(0).toUpperCase()}${c.slice(1)}`] ?? c
    );
    const lista = new Intl.ListFormat(idioma(), { type: 'conjunction' }).format(nombres);
    return (diferidos.omitido ?? '').replace('{lista}', lista);
  });
  /**
   * La barra, ya agrupada y sin lo que no aplica ahora mismo.
   *
   * Depende de si hay selección: la familia que actúa sobre lo elegido aparece
   * cuando hay algo elegido. Antes se pintaban los veintidós controles siempre,
   * seguidos y del mismo tamaño, y cuatro de ellos no hacían nada al pulsarlos.
   */
  const todasLasFamilias = $derived(
    barraDelLector({
      capacidades: sesion.capabilities,
      haySeleccion: seleccion(estado) !== null,
      dividido,
      cabeDividir,
      hayIa
    })
  );

  /**
   * La barra de siempre y la de lo seleccionado, **separadas**.
   *
   * Se pidió el 2026-09-18: al elegir una línea, las acciones sobre lo
   * elegido entraban en la misma barra y la alargaban, así que todo lo demás se
   * desplazaba justo cuando la mano ya iba hacia un botón. Ahora salen en una
   * barra propia **al lado**, con la misma forma: la de siempre no cambia de
   * tamaño ni de sitio, que es lo que permite aprenderse dónde está cada cosa.
   */
  const familias = $derived(todasLasFamilias.filter((f) => f.grupo !== 'seleccion'));
  const familiaDeSeleccion = $derived(
    todasLasFamilias.find((f) => f.grupo === 'seleccion') ?? null
  );

  /**
   * Cómo se ve un control según lo que esté pasando.
   *
   * Tres estados y no dos, porque significan cosas distintas: **abierto** es un
   * panel desplegado o un modo puesto —se anuncia con `aria-expanded` o
   * `aria-pressed`, según sea una divulgación o una elección—; **funcionando** es
   * algo que está ocurriendo ahora mismo, como la voz narrando,
   * y lleva su propio color. Antes la barra no decía
   * ninguno de los dos salvo para los paneles: leer en voz alta y tener el panel
   * de voz abierto se veían idénticos.
   */
  /** Los que son un modo puesto: se anuncian como elección, siempre, puesta o no. */
  const MODOS: readonly IdDeComando[] = ['inmersion', 'dividir', 'trazo', 'pantalla-completa'];

  function estadoDelComando(id: IdDeComando): {
    abierto: boolean;
    esModo: boolean;
    elegido: boolean;
    funcionando: boolean;
  } {
    const comando = COMANDOS.find((c) => c.id === id);
    const panelAbierto = comando?.panel ? estado.panel === comando.panel : false;
    const elegido =
      (id === 'inmersion' && estado.inmersivo) ||
      (id === 'dividir' && dividido) ||
      (id === 'trazo' && estado.dibujando) ||
      (id === 'pantalla-completa' && estado.pantallaCompleta);
    const funcionando = id === 'voz' && vozAqui !== 'parada';
    return { abierto: panelAbierto, esModo: MODOS.includes(id), elegido, funcionando };
  }

  /**
   * Las teclas que se recuerdan al entrar en inmersión.
   *
   * En inmersión no queda ningún control a la vista, así que hay que decir por
   * dónde se vuelve. Se muestra al entrar y se retira solo: un recordatorio
   * permanente sería otra barra, y la inmersión existe para no tener ninguna.
   */
  const recordatorio = $derived(
    controles.filter((c) =>
      ['anotar', 'anotaciones', 'indice', 'ajustes-del-libro', 'salir'].includes(c.id)
    )
  );

  let recordando = $state(false);

  $effect(() => {
    if (!estado.inmersivo) {
      recordando = false;
      return;
    }
    recordando = true;
    const temporizador = setTimeout(() => (recordando = false), 4000);
    return () => clearTimeout(temporizador);
  });
  const rango = $derived(seleccion(estado));

  /*
   * **Lo que se narra, leído aparte del estado entero.** Medida del 2026-09-11.
   *
   * El efecto de abajo leía `estado.bloques` y `estado.locator` directamente, así
   * que corría con cada tecla, porque cada tecla sustituye `estado`. Y cada vez el
   * narrador volvía a partir en frases el capítulo entero: perfilado en Chromium
   * sobre un capítulo de mil seiscientos párrafos, partir frases se llevaba 1,9 de
   * los 3 segundos que costaban cuarenta flechas. Leídos aquí, la lista de bloques y
   * el locator siguen siendo los mismos objetos al mover el cursor, y el efecto no
   * vuelve a correr hasta que cambian de verdad.
   */
  const bloquesParaNarrar = $derived(estado.bloques);
  /** Un PDF: el texto son renglones sobre una imagen, no párrafos. */
  const paginasFijas = $derived(contenido?.kind === 'image');
  const locatorParaNarrar = $derived(estado.locator);

  /*
   * Lo que hay para narrar. El narrador es uno solo en toda la aplicación
   * —hay una salida de audio—, así que el lector no lo posee: le dice qué tiene
   * delante y él decide. Cambiar de documento le hace callar, que es lo que hay
   * que hacer con una voz que estaba diciendo un texto que ya no está.
   *
   * Con dos libros a la vista, la voz tiene **un dueño**: si los dos le dictaran su
   * texto se la quitarían sin parar, y los dos se moverían con un párrafo ajeno.
   */
  const quienSoy = $derived(conBarraInferior ? sesion.fileId : `${sesion.fileId}|2`);
  const vozAqui = $derived(narrador.documento === quienSoy ? narrador.estado.estado : 'parada');
  let dictado: string | null = null;

  function dictar(): void {
    dictado = quienSoy;
    narrador.registrar(bloquesParaNarrar, locatorParaNarrar, quienSoy, sesion.language, {
      corridos: paginasFijas,
      alAcabar: () => {
        const siguiente = contiguo(1);
        if (siguiente) void irA(siguiente);
        return siguiente !== null;
      }
    });
  }

  $effect(() => {
    void [bloquesParaNarrar, locatorParaNarrar, paginasFijas, quienSoy, sesion.language];
    const [solo, manda] = [!dividido, activo];
    untrack(() => {
      const mia = narrador.documento === quienSoy || narrador.documento === dictado;
      const libre = manda && narrador.estado.estado === 'parada';
      if (solo || mia || libre) dictar();
    });
  });

  /** Empieza, pausa o sigue la voz. La que habla se pausa antes de cambiar de libro. */
  export function narrar(): void {
    if (vozAqui === 'parada' && narrador.estado.estado !== 'hablando') dictar();
    narrador.alternar(bloqueParaNarrar());
  }

  /** Índice plano del documento, para navegar por él con el teclado. */
  const indice = $derived(indicePlano(sesion.navigation.entries));
  /** Los trozos del libro en su orden, estén o no en el índice. */
  const recursos = $derived(sesion.navigation.resources);

  /** Dónde está la lectura, para la barra de posición. */
  const posicion = $derived(posicionDe(estado.locator, sesion.navigation.entries, recursos));
  /** El capítulo en el idioma de la interfaz: «Sección 3» lo pone el runtime. */
  const capituloVisible = $derived(
    posicion.capitulo === null
      ? null
      : tituloDeEntrada(posicion.capitulo, textos().lector.pagina, textos().lector.seccion)
  );

  /*
   * Lo que queda del libro a tu ritmo. El ritmo se pide una vez por
   * documento -sale de las sesiones ya cerradas, que no cambian mientras se lee- y
   * lo que queda se recalcula con la posición de ahora. Sin ritmo, no se dice nada.
   */
  let ritmo = $state<ReadingPace | null>(null);
  $effect(() => {
    const edicion = sesion.editionId;
    ritmo = null;
    readingPace(edicion)
      .then((r) => {
        if (sesion.editionId === edicion) ritmo = r;
      })
      .catch(() => undefined);
  });
  const quedaActual = $derived(queda(ritmo, estado.locator.locations.totalProgression ?? null));
  const loQueQueda = $derived(textoDeQueda(quedaActual));

  $effect(() => {
    alCambiarPosicion?.({
      capitulo: capituloVisible,
      porcentaje: posicion.porcentaje,
      datos: {
        pagina: posicion.pagina,
        paginasTotales: posicion.paginasTotales,
        capituloNumero: posicion.capituloNumero,
        capitulosTotales: posicion.capitulosTotales,
        queda: quedaActual
      },
      componer: (datos, t) => detalleDePosicion(datos, t, textoDeQueda)
    });
  });

  // Controles flotantes auto-ocultables reservados EXCLUSIVAMENTE para pantalla completa / inmersión.
  let controlesInmersivosVisibles = $state(false);
  let temporizadorInmersivo: ReturnType<typeof setTimeout> | null = null;

  $effect(() => {
    if (!estado.inmersivo) {
      controlesInmersivosVisibles = false;
      if (temporizadorInmersivo) {
        clearTimeout(temporizadorInmersivo);
        temporizadorInmersivo = null;
      }
      return;
    }
    let ultimoX = -1;
    let ultimoY = -1;
    const revelar = (x?: number, y?: number) => {
      if (typeof x === 'number' && typeof y === 'number') {
        if (x === ultimoX && y === ultimoY) return;
        ultimoX = x;
        ultimoY = y;
      }
      controlesInmersivosVisibles = true;
      if (temporizadorInmersivo) clearTimeout(temporizadorInmersivo);
      temporizadorInmersivo = setTimeout(() => {
        controlesInmersivosVisibles = false;
      }, 3500);
    };
    const alMover = (e: MouseEvent) => revelar(e.screenX, e.screenY);
    window.addEventListener('mousemove', alMover);
    return () => {
      window.removeEventListener('mousemove', alMover);
      if (temporizadorInmersivo) {
        clearTimeout(temporizadorInmersivo);
        temporizadorInmersivo = null;
      }
    };
  });

  let anuncioDondeEstoy = $state('');

  function anunciarDondeEstoy(): void {
    const encabezado = superficie?.encabezadoMasCercano?.() ?? null;
    const calculado = anuncioDePosicion(posicion, encabezado, {
      seccion: texto('seccion'),
      de: texto('de'),
      pagina: texto('pagina')
    });
    const fallback = sesion.title || `${posicion.porcentaje ?? 0} %`;
    const nuevo = calculado || fallback;
    if (!nuevo) return;
    if (anuncioDondeEstoy === nuevo) {
      anuncioDondeEstoy = '';
      setTimeout(() => {
        anuncioDondeEstoy = nuevo;
      }, 50);
    } else {
      anuncioDondeEstoy = nuevo;
    }
    notificar.informacion(nuevo);
  }

  /*
   * **El capítulo como texto, y no como el estado entero.** Es una medida del
   * 2026-09-11.
   *
   * `estado` se sustituye con cada tecla, y las marcas, los puntos y la tinta del
   * capítulo leían `estado.locator.href` directamente: cada flecha los rehacía como
   * listas nuevas, y la superficie, al recibir listas nuevas, volvía a recorrer y
   * normalizar el capítulo entero para colocarlas. Medido en WebKitGTK, mover el
   * cursor costaba 18 ms con cincuenta párrafos, 35 con cuatrocientos y 115 con mil
   * seiscientos, casi todo en ese recálculo.
   *
   * Leído aquí como cadena, el valor no cambia al mover el cursor, y lo que depende
   * de él no se vuelve a calcular hasta que cambia de verdad el capítulo.
   */
  const capituloActual = $derived(estado.locator.href);

  const elNarrador = $derived(leerEscenario(escenario));
  /** Sale con la voz y se va con ella: sin nada que leer, el libro entero. */
  const conNarrador = $derived(
    elNarrador.visible && activo && !dividido && (vozAqui !== 'parada' || Boolean(audio?.preparado))
  );

  /** Lo que se dice, venga de la voz en vivo o de un audio preparado. */
  const fraseQueSuena = $derived.by(() => {
    if (vozAqui !== 'parada') return narrador.frase;
    const marcas = audio?.preparado?.marks;
    const marca = marcas?.[audio?.marca ?? -1];
    return marca ? textoDeLaMarca(marca, marcas?.[(audio?.marca ?? 0) + 1]) : '';
  });

  let estabaEnPausa = false;
  $effect(() => {
    const enPausa = vozAqui === 'pausada' || Boolean(audio?.preparado && !audio.sonando);
    if (estabaEnPausa && !enPausa) untrack(() => superficie?.volverALaVoz());
    estabaEnPausa = enPausa;
  });

  /**
   * En una esquina el texto rodea al narrador. En un PDF la página es una imagen y no se
   * puede recolocar: ahí se queda en el margen, del lado que se eligió.
   */
  const enEsquina = $derived(conNarrador && elNarrador.colocacion === 'cuadro');
  const flotando = $derived(enEsquina && contenido?.kind === 'markup');
  let [anchoDelNarrador, altoDelNarrador] = $state([0, 0]);
  /** Lo que lo separa del borde y del texto. */
  const aire = $derived.by(() => {
    void anchoDelNarrador;
    const suyo = cajaDeLectura?.querySelector('.nb-lectura-narrador');
    return suyo ? Number.parseFloat(getComputedStyle(suyo).marginLeft) || 0 : 0;
  });
  const huecoDelNarrador = $derived(
    flotando && anchoDelNarrador
      ? {
          arriba: elNarrador.esquina.startsWith('arriba'),
          derecha: elNarrador.esquina.endsWith('derecha'),
          ancho: anchoDelNarrador + aire * 2,
          alto: altoDelNarrador + aire * 2
        }
      : null
  );

  /** Arrastrado, se queda en la esquina más cercana. */
  const arrastreDelNarrador = $derived(
    enEsquina &&
      arrastrable(
        () => cajaDeLectura,
        (esquina) => {
          if (esquina !== elNarrador.esquina)
            alCambiarEscenario?.(JSON.stringify({ ...elNarrador, esquina }));
        }
      )
  );
  let cajaDeLectura = $state<HTMLElement | null>(null);

  function textoDeLaMarca(marca: AudioMark, siguiente: AudioMark | undefined): string {
    const desde = desplazamientoDe(marca.locator, capituloActual);
    if (desde === null) return '';
    const hasta = siguiente ? desplazamientoDe(siguiente.locator, capituloActual) : null;
    return superficie?.textoEntre(desde, hasta) ?? '';
  }
  const tituloDeLectura = $derived(
    sesion.mediaType === 'application/epub+zip'
      ? (posicion.capitulo ?? sesion.locator.title ?? sesion.title)
      : sesion.title
  );

  /*
   * Las anotaciones de **este** capítulo, en coordenadas del runtime.
   *
   * Se recalculan al cambiar de capítulo y al anotar, que son las dos veces que
   * cambia lo que hay que pintar. No dependen de la composición: mover el cuerpo
   * de letra no mueve un carácter de sitio dentro del texto.
   */
  const paginaActual = $derived(estado.locator.locations.position ?? null);
  const marcasDelCapitulo = $derived(
    anotacionesDelCapitulo(anotaciones, capituloActual, paginaActual)
  );

  /*
   * Los puntos: los marcadores del capítulo y el separador.
   *
   * El separador sale de `sesion.locator` y **no** de `estado.locator`, y la
   * diferencia es la que lo hace útil: el segundo se mueve contigo mientras
   * lees, así que una cinta ahí señalaría siempre donde ya estás mirando. El
   * primero es por dónde ibas **al abrir el libro**, que es justo lo que una
   * cinta de papel recuerda mientras el libro está abierto.
   */
  const puntosDelCapitulo = $derived.by(() => {
    const marcadores = marcadoresDelCapitulo(anotaciones, capituloActual);
    const inicio = desplazamientoDe(sesion.locator, capituloActual);
    if (inicio === null) return marcadores;
    return [...marcadores, { id: 'separador', clase: 'separador' as const, inicio }];
  });

  /**
   * Guarda un trazo recién dibujado.
   *
   * Se ancla al bloque donde se apoyó el lápiz, con la misma forma de locator que
   * un marcador: el trazo señala una zona, no un tramo de caracteres.
   */
  async function guardarTrazo(cita: string, tinta: string) {
    try {
      const ancla = await locatorForSelection(sesion.fileId, cita);
      await createAnnotation(sesion.editionId, 'drawing', null, ancla, tinta);
      alAnotar?.();
      notificar.exito(avisos().trazoGuardado);
    } catch (e) {
      // Un trazo que no se puede guardar **se dice**: la tinta desaparece de la
      // pantalla al soltar, así que sin aviso parecería que se guardó.
      notificar.error(codigoDeError(e) ?? 'INTERNAL');
    }
  }

  /** Los trazos libres del capítulo, con su geometría ya interpretada. */
  const tintaDelCapituloActual = $derived(tintaDelCapitulo(anotaciones, capituloActual));

  // Abrir otro documento reinicia la lectura, pero no el modo: quien lee inmerso
  // y abre el siguiente libro no quiere que le devuelvan la carcasa.
  //
  // La única dependencia es el documento. El modo se lee con `untrack` porque
  // este efecto **escribe** el estado: leerlo sin más lo convertiría en
  // dependencia de sí mismo y el efecto se repetiría sin fin.
  $effect(() => {
    const documento = sesion.fileId;
    const anterior = untrack(() => estado.inmersivo);
    const inicio = untrack(() => desde ?? sesion.locator);
    estado = { ...estadoInicial(inicio), inmersivo: anterior };
    void pintar(inicio);
    void documento;
  });

  // Soltada la selección libre -marcada, o movido el cursor-, se quita también la
  // del navegador: si no, seguiría pintada encima de lo que ya se anotó.
  $effect(() => {
    if (!estado.libre) untrack(() => window.getSelection()?.removeAllRanges());
  });

  // Quien monta esta vista guarda por dónde va, para volver ahí si la desmonta.
  $effect(() => {
    alMoverse?.(estado.locator);
  });

  // Quien escucha guarda el modo, y guardarlo vuelve a renderizar el lector: si
  // se avisara en cada pasada del efecto, el aviso se alimentaría a sí mismo. Se
  // avisa del cambio, no de la pasada. No es estado reactivo a propósito: lo lee
  // el mismo efecto que lo escribe.
  let ultimoModo: string | null = null;

  $effect(() => {
    const modo = { inmersivo: estado.inmersivo, panel: estado.panel };
    const huella = JSON.stringify(modo);
    if (huella === ultimoModo) return;
    ultimoModo = huella;
    alCambiarModo?.(modo);
  });

  // El destino entra por la prop y la navegación es asíncrona: leer el estado
  // dentro de `irA` ocurre ya fuera del rastreo, así que este efecto solo
  // depende de `objetivo`, que es lo que se quiere.
  $effect(() => {
    const destino = objetivo;
    if (!destino) return;
    untrack(() => void (vaConElAudio(destino) ? acompanar(destino) : irA(destino)));
  });

  // El campo de la nota recibe el foco al abrirse: si no, escribir exigiría
  // alcanzarlo con el ratón, que es justo lo que el criterio prohíbe.
  $effect(() => {
    if (!estado.redaccion) return;
    campoDeNota?.focus();
    // Y lo que se anota queda a la vista, por encima del editor.
    const alto = cajaDeNota?.getBoundingClientRect().height ?? 0;
    untrack(() => superficie?.despejar(alto + 16));
  });

  /**
   * Lo que se pinta como imagen. Para ellos el tamaño de la página y la capa de
   * texto se piden **a la vez** que la página, no después: eran tres viajes al
   * runtime en fila por cada vuelta de página.
   */
  const MEDIOS_DE_IMAGEN = new Set(['application/pdf', 'application/vnd.comicbook+zip']);

  interface Pintado {
    contenido: Rendered;
    tamano: PageSize | null;
    capa: TextLayer | null;
  }

  /**
   * Lo precargado: la página o el capítulo siguiente se piden en cuanto se pinta
   * el actual, y pasar página encuentra la respuesta ya hecha. Pocas entradas:
   * el siguiente, el anterior y poco más.
   */
  const precargados = new Map<string, Promise<Pintado>>();
  const PRECARGADOS_MAXIMO = 4;

  const claveDe = (locator: Locator): string =>
    `${locator.href}|${locator.locations.position ?? ''}|${locator.locations.progression ?? ''}`;

  async function pedirPintado(locator: Locator): Promise<Pintado> {
    const fileId = sesion.fileId;
    if (MEDIOS_DE_IMAGEN.has(sesion.mediaType)) {
      const [contenido, tamano, capa] = await Promise.all([
        renderDocument(fileId, locator),
        opcional(() => pageSize(fileId, locator)),
        opcional(() => textLayer(fileId, locator))
      ]);
      return { contenido, tamano, capa };
    }
    const contenido = await renderDocument(fileId, locator);
    // Un formato no previsto que resulte pintarse como imagen sigue teniendo su
    // tamaño y su capa; pedirlos para un EPUB costaba dos viajes que volvían con
    // FORMAT_UNSUPPORTED en cada apertura.
    if (contenido.kind === 'markup') return { contenido, tamano: null, capa: null };
    const [tamano, capa] = await Promise.all([
      opcional(() => pageSize(fileId, locator)),
      opcional(() => textLayer(fileId, locator))
    ]);
    return { contenido, tamano, capa };
  }

  function pintadoDe(locator: Locator): Promise<Pintado> {
    const clave = claveDe(locator);
    const hecho = precargados.get(clave);
    if (hecho) {
      precargados.delete(clave);
      return hecho;
    }
    return pedirPintado(locator);
  }

  /** Pide de antemano lo que viene después, sin bloquear nada ni avisar de fallos. */
  function precargar(locator: Locator | null) {
    if (!locator) return;
    const clave = claveDe(locator);
    if (precargados.has(clave)) return;
    const pedido = pedirPintado(locator);
    // Un fallo de lo precargado no es de nadie: se olvida y se pedirá en serio.
    pedido.catch(() => precargados.delete(clave));
    precargados.set(clave, pedido);
    while (precargados.size > PRECARGADOS_MAXIMO) {
      const primera = precargados.keys().next().value;
      if (primera === undefined) break;
      precargados.delete(primera);
    }
  }

  async function pintar(locator: Locator, fraccion: number | null = null) {
    fallo = null;
    let pintado: Pintado;
    try {
      pintado = await pintadoDe(locator);
    } catch (error) {
      contenido = null;
      fallo = mensajeDeError(error);
      return;
    }
    contenido = pintado.contenido;
    tamano = pintado.tamano;
    capa = pintado.capa;

    // Y la vista va a donde dice el locator, no al principio del capítulo.
    await tick();
    requestAnimationFrame(() =>
      fraccion === null ? superficie?.situar(locator) : superficie?.situarEn(fraccion)
    );

    // Con lo actual ya en pantalla, se adelanta lo siguiente, que es lo que se
    // pide casi siempre, y cuando el hilo esté libre.
    const siguiente = contiguo(1);
    const programar =
      typeof requestIdleCallback === 'function'
        ? (f: () => void) => requestIdleCallback(f, { timeout: 500 })
        : (f: () => void) => setTimeout(f, 50);
    programar(() => precargar(siguiente));
  }

  /**
   * Apunta ya por dónde se va, sin esperar al reposo del desplazamiento.
   *
   * Lo llama la carcasa antes de cerrar el documento: cerrar con la cruz no
   * pasaba por `salir` y la posición de los últimos segundos se perdía.
   */
  export async function guardarPosicion(): Promise<void> {
    const aqui = superficie?.citaActual() ?? null;
    if (aqui) await anotarDondeSeQuedo(aqui.cita, aqui.antes, aqui.alFinal);
    else await saveProgress(sesion.fileId, estado.locator).catch(() => {});
  }

  /** Cuántas veces se ha movido la lectura. No se pinta: solo se compara. */
  let saltos = 0;

  /** Si es la frase que suena ahora, dentro del capítulo que ya se ve. */
  function vaConElAudio(destino: Locator): boolean {
    const suena = audio?.preparado?.marks[audio.marca]?.locator;
    return (
      suena?.href === destino.href &&
      suena.href === estado.locator.href &&
      suena.locations.fragments?.[0] === destino.locations.fragments?.[0]
    );
  }

  /**
   * Apunta por dónde va el audio. No vuelve a pintar el capítulo: a la frase ya la sigue la
   * superficie, y colocarlo otra vez en cada una lo haría saltar.
   */
  async function acompanar(destino: Locator) {
    estado = { ...estado, locator: destino };
    await saveProgress(sesion.fileId, destino).catch((error: unknown) => {
      fallo = mensajeDeError(error);
    });
  }

  /** Mueve la lectura a un locator y lo deja apuntado en el progreso. */
  /** `fraccion` lleva a esa parte del trozo, de 0 a 1, en lugar de a su sitio exacto. */
  async function irA(destino: Locator, fraccion: number | null = null) {
    fallo = null;
    saltos += 1;
    try {
      await saveProgress(sesion.fileId, destino);
    } catch (error) {
      fallo = mensajeDeError(error);
      return;
    }
    estado = { ...estado, locator: destino, cursor: -1, ancla: null };
    await pintar(destino, fraccion);
  }

  async function opcional<T>(pedir: () => Promise<T>): Promise<T | null> {
    try {
      return await pedir();
    } catch {
      return null;
    }
  }

  async function ejecutar(efecto: Efecto) {
    fallo = null;
    try {
      switch (efecto.tipo) {
        case 'pagina': {
          if (superficie && superficie.avanzar(efecto.direccion)) return;
          const destino = contiguo(efecto.direccion);
          if (!destino) return;
          direccionPase = efecto.direccion;
          // El progreso lo mueve el runtime, que además dice con qué precisión
          // se resolvió: la interfaz avisa en lugar de colocar al usuario en un
          // sitio parecido sin decírselo. Hacia atrás se entra por el final, que es
          // lo que va justo antes.
          await irA(destino, efecto.direccion === -1 ? 1 : null);
          return;
        }

        case 'consultar':
          await consultar(terminoInicial(efecto.seleccion), efecto.seleccion);
          return;

        case 'anotar': {
          const ancla = await locatorForSelection(sesion.fileId, efecto.cita, efecto.antes);
          await createAnnotation(sesion.editionId, efecto.clase, efecto.cuerpo, ancla);
          alAnotar?.();
          // Se confirma porque **no se ve**: la anotación se guarda en un panel
          // que puede estar cerrado, y en lectura inmersiva no hay panel
          // ninguno. Sin esto, anotar y no anotar se veían igual.
          /*
           * Cada clase confirma con su nombre.
           *
           * Con dos clases un ternario se leía; con tres deja de leerse, y sobre
           * todo deja de avisar cuando llega una cuarta: un mapa por clase obliga
           * a decidir el texto al añadirla, mientras que el ternario habría
           * mandado el subrayado a decir "anotación guardada" sin que nadie se
           * enterase.
           */
          const CONFIRMACION = {
            highlight: avisos().resaltadoGuardado,
            underline: avisos().subrayadoGuardado,
            note: avisos().anotacionGuardada
          } as const;
          notificar.exito(CONFIRMACION[efecto.clase]);
          return;
        }

        case 'marcador': {
          const cual = await ponerMarcador(sesion.fileId);
          alAnotar?.();
          notificar.exito(avisos()[cual]);
          return;
        }

        case 'donde-estoy':
          anunciarDondeEstoy();
          return;

        case 'capitulo': {
          const destino = vecino(efecto.direccion);
          if (!destino) return;
          direccionPase = efecto.direccion;
          await irA(destino);
          return;
        }

        case 'avance':
          fijarAvance(velocidadDeAvance > 0 ? 0 : 1);
          return;

        case 'pantalla-completa':
          await setFullscreen(efecto.activa);
      }
    } catch (error) {
      fallo = mensajeDeError(error);
      notificar.error(fallo, codigoDeError(error) ?? undefined);
    }
  }

  /**
   * Consulta una palabra y va contando lo que pasa.
   *
   * Avisa dos veces: al empezar, para que el panel enseñe la palabra y que se
   * está consultando, y al terminar con lo que haya. Sin lo primero, el panel
   * aparecería vacío hasta que respondiera el diccionario, y un panel vacío se
   * lee como "no hay nada".
   *
   * **No toca el estado del lector.** Ni el locator, ni el cursor, ni la
   * selección: es el criterio de aceptación, y aquí es que no hay
   * ninguna asignación que pudiera moverlos.
   */
  async function consultar(termino: string, seleccion: string) {
    if (!termino) {
      alConsultar?.({ termino: '', seleccion, resultado: null, cargando: false, error: null });
      return;
    }

    alConsultar?.({ termino, seleccion, resultado: null, cargando: true, error: null });

    let resultado: LookupOutcome | null = null;
    let error: string | null = null;
    try {
      // El párrafo viaja como contexto y la palabra como término: un
      // diccionario responde por la palabra y un traductor usa la frase. Es la
      // distinción que el contrato ya declaraba.
      resultado = await lookupSelection(
        termino,
        seleccion || null,
        null,
        sesion.editionId,
        estado.locator
      );
    } catch (fallo) {
      // El código, no el mensaje: el panel distingue "no hay ningún diccionario"
      // de "falló", y son dos textos distintos para quien lo lee.
      error = fallo instanceof Error && 'code' in fallo ? String(fallo.code) : 'INTERNAL';
    }

    alConsultar?.({ termino, seleccion, resultado, cargando: false, error });
  }

  // Elegir otra palabra en el panel entra por aquí, igual que el salto del
  // índice entra por `objetivo`: los paneles los monta la carcasa y no pueden
  // llamar a esta vista.
  $effect(() => {
    if (palabraPedida)
      void consultar(
        palabraPedida,
        untrack(() => seleccionConsultada)
      );
  });

  /** Si detrás de este capítulo no hay más. Uno puede tener varias entradas en el índice. */
  function enElUltimo(): boolean {
    // Un documento de páginas tiene un solo recurso: ahí la última es la última página.
    return contiguo(1) === null;
  }

  /** El capítulo de antes o de después en el índice, saltando los que empiezan aquí mismo. */
  function vecino(direccion: 1 | -1): Locator | null {
    const actual = indiceDeEntrada(indice, estado.locator, recursos);
    const suyo = indice[actual]?.locator;
    for (let i = actual + direccion; i >= 0 && i < indice.length; i += direccion) {
      const otro = indice[i]?.locator;
      if (otro && !(suyo && mismoSitio(otro, suyo))) return otro;
    }
    return null;
  }

  /**
   * Lo que hay al pasar la página: el trozo contiguo en el orden del libro. El índice no
   * sirve para esto, porque se deja partes sin nombrar y entonces se saltaban.
   */
  function contiguo(direccion: 1 | -1): Locator | null {
    const aqui = recursos.findIndex((r) => sinAncla(r.href) === sinAncla(capituloActual));
    return aqui < 0 ? vecino(direccion) : (recursos[aqui + direccion] ?? null);
  }

  /**
   * Controles a los que el teclado les pertenece mientras tienen el foco.
   *
   * Un botón no está: sobre un botón las letras no son letras, y los atajos del
   * lector tienen que seguir funcionando con el foco en la barra.
   */
  const CAMPOS = new Set(['INPUT', 'TEXTAREA', 'SELECT']);

  /**
   * Si el foco está dentro de un campo, sea de quien sea.
   *
   * **No basta con mirar la redacción de este lector.** Lo aprendimos con el
   * panel de anotaciones: escribir "empieza" dentro de su campo
   * disparaba la lectura inmersiva por la `z`, porque el lector escucha en
   * `window` y no sabía que había otro campo abierto en la carcasa. El registro
   * ya decía que `escribiendo` significa "el foco está dentro de un campo de
   * texto"; lo que había debajo era una aproximación que dejó de valer en cuanto
   * hubo un segundo campo.
   */
  function elFocoEstaEnUnCampo(): boolean {
    const activo = document.activeElement as HTMLElement | null;
    if (!activo) return false;
    return CAMPOS.has(activo.tagName) || activo.isContentEditable;
  }

  /**
   * Comandos cuya consecuencia es de la carcasa y no de este lector.
   *
   * Se avisa y se aplica igual la transición, que para estos cuatro no toca
   * nada: así el registro de comandos sigue siendo la única fuente de lo que
   * hace cada tecla, y no hay una segunda lista aquí que pueda divergir.
   */
  function contarALaCarcasa(comando: Comando): void {
    switch (comando.id) {
      case 'dividir':
        alDividir?.();
        return;
      case 'cambiar-mitad':
        alCambiarMitad?.();
        return;
      case 'estrechar-mitad':
        alRepartir?.(-1);
        return;
      case 'ensanchar-mitad':
        alRepartir?.(1);
        return;
      default:
    }
  }

  /**
   * Apunta la posición a la que el usuario ha llegado desplazándose.
   *
   * El Locator lo construye **el runtime** a partir de la cita, no esta capa.
   * Escribirle solo la progresión, como se hacía, dejaba los demás selectores
   * apuntando a donde se estaba antes: un Locator que dice dos cosas a la vez,
   * que es justo lo que ADR-004 existe para que no ocurra. Y como la biblioteca
   * lee `totalProgression`, que ese camino nunca tocaba, la barra de progreso no
   * se movía por mucho que se leyera.
   *
   * Un fallo aquí no interrumpe la lectura: desplazarse tiene que seguir
   * funcionando aunque no se pueda apuntar dónde se llegó.
   */
  async function anotarDondeSeQuedo(cita: string, antes: string, alFinal: boolean) {
    const salto = saltos;
    try {
      let ancla = await locatorForSelection(sesion.fileId, cita, antes);
      // Se saltó a otro sitio mientras tanto, o el párrafo se repite en otro
      // capítulo y se ancló allí: la página enseñaría uno y se apuntaría otro.
      if (salto !== saltos || sinAncla(ancla.href) !== sinAncla(capituloActual)) return;
      // En un PDF todo es el mismo recurso: lo que dice si es otro sitio es la página.
      const [suya, vista] = [ancla.locations.position, estado.locator.locations.position];
      if (typeof suya === 'number' && typeof vista === 'number' && suya !== vista) return;
      // La cita dice dónde empieza el último párrafo. Con su final a la vista está todo
      // leído, y en un relato corto ese párrafo es más de un 1 %: no llegaba a terminado.
      if (alFinal && enElUltimo())
        ancla = { ...ancla, locations: { ...ancla.locations, totalProgression: 1 } };
      estado = { ...estado, locator: ancla };
      await saveProgress(sesion.fileId, ancla);
    } catch {
      // El runtime ya lo registró. Insistir aquí solo llenaría la consola.
    }
  }

  function ejecutarComando(comando: Comando): void {
    // Pasar página pinta aunque no desplace: la preparación de fondo se aparta
    // igual.
    if (comando.id.startsWith('pagina-') || comando.id.startsWith('bloque-')) {
      avisarQueElLectorPinta();
    }
    // Sin cursor todavía, la primera flecha empieza por el párrafo que se ve y no
    // por el primero del capítulo: al reabrir un libro a mitad de escena, la
    // flecha devolvía al título de la escena.
    if (estado.cursor < 0 && /^(bloque|extender)-/.test(comando.id) && superficie) {
      const visible = superficie.bloqueParaNarrar();
      const ajuste = comando.id.endsWith('siguiente')
        ? -1
        : comando.id.endsWith('anterior')
          ? 1
          : 0;
      estado = {
        ...estado,
        cursor: comando.id.startsWith('extender') ? visible : visible + ajuste
      };
    }
    const transicion = aplicar(estado, comando);
    // Salir con el estado intacto significa que no quedaba nada interno que
    // cerrar —ni panel, ni selección, ni nota a medias—, así que el comando
    // sale del lector. Se apunta la posición antes, y igual que la cruz: la frase
    // que se ve, no el último locator en reposo, que tras desplazarse puede ir
    // unos párrafos por detrás. Escape y la cruz son la misma salida.
    if (transicion.estado === estado && comando.id === 'salir') {
      void guardarPosicion()
        .catch(() => {
          // Guardado por el runtime o no, salir no se puede quedar bloqueado.
        })
        .finally(() => alSalir?.());
      return;
    }
    estado = transicion.estado;
    if (transicion.efecto) void ejecutar(transicion.efecto);
    contarALaCarcasa(comando);
  }

  function despachar(pulsacion: Pulsacion) {
    const comando = comandoParaTecla(pulsacion, {
      capacidades: sesion.capabilities,
      haySeleccion: rango !== null,
      escribiendo: estado.redaccion !== null || elFocoEstaEnUnCampo(),
      hayIa
    });
    if (!comando) return false;

    ejecutarComando(comando);
    return true;
  }

  /*
   * El avance automático: la lectura se mueve sola a un ritmo.
   *
   * En continuo se desplaza poco a poco; en paginado pasa una página cada cierto
   * tiempo, porque desplazar una página que no se desplaza no mueve nada. Al
   * acabar el capítulo sigue con el siguiente por el mismo camino que la tecla
   * de pasar página. Lo enciende la tecla `g` o el teléfono con Leer en el PC.
   */
  /** Píxeles por segundo a velocidad 1, en continuo. */
  const PIXELES_POR_SEGUNDO = 40;
  /** Segundos por página a velocidad 1, en paginado. */
  const SEGUNDOS_POR_PAGINA = 20;
  let velocidadDeAvance = $state(0);
  let marcoDeAvance: number | null = null;
  let relojDeAvance: ReturnType<typeof setTimeout> | null = null;
  let ultimoMarco: number | null = null;
  let acumuladoDeAvance = 0;

  function pararAvance() {
    if (marcoDeAvance !== null) cancelAnimationFrame(marcoDeAvance);
    if (relojDeAvance !== null) clearTimeout(relojDeAvance);
    marcoDeAvance = null;
    relojDeAvance = null;
    ultimoMarco = null;
    acumuladoDeAvance = 0;
  }

  /*
   * En paginado basta un reloj de cuarto de segundo: pedir sesenta fotogramas
   * por segundo para esperar veinte a pasar página es trabajo de balde, y el
   * navegador no da fotogramas a una ventana tapada, así que el avance que se
   * pide desde el teléfono con otra ventana delante no pasaría de página.
   */
  function siguientePaso() {
    if (superficie?.paginada()) {
      relojDeAvance = setTimeout(() => pasoDeAvance(performance.now()), 250);
    } else {
      marcoDeAvance = requestAnimationFrame(pasoDeAvance);
    }
  }

  function pasoDeAvance(ahora: number) {
    marcoDeAvance = null;
    relojDeAvance = null;
    if (velocidadDeAvance <= 0 || !superficie) return;
    const paginada = superficie.paginada();
    const tope = paginada ? 1 : 0.25;
    const segundos = ultimoMarco === null ? 0 : Math.min((ahora - ultimoMarco) / 1000, tope);
    ultimoMarco = ahora;
    if (paginada) {
      acumuladoDeAvance += segundos * velocidadDeAvance;
      if (acumuladoDeAvance >= SEGUNDOS_POR_PAGINA) {
        acumuladoDeAvance = 0;
        void ejecutar({ tipo: 'pagina', direccion: 1 });
      }
    } else {
      acumuladoDeAvance += segundos * velocidadDeAvance * PIXELES_POR_SEGUNDO;
      const px = Math.floor(acumuladoDeAvance);
      if (px >= 1) {
        acumuladoDeAvance -= px;
        if (!superficie.desplazar(px)) void ejecutar({ tipo: 'pagina', direccion: 1 });
      }
    }
    siguientePaso();
  }

  function fijarAvance(velocidad: number) {
    velocidadDeAvance = Math.max(0, Math.min(velocidad, 10));
    pararAvance();
    if (velocidadDeAvance > 0) siguientePaso();
  }

  $effect(() => () => pararAvance());

  /**
   * Una orden de Leer en el PC (ADR-016).
   *
   * Los comandos entran por `ejecutarComando`, el mismo camino que el teclado:
   * el teléfono es un teclado más y no una segunda forma de mover el lector. Un
   * comando que este documento no ofrece se ignora, igual que su tecla.
   */
  function comandoRemoto(id: string): void {
    // Lo que en el teclado abre un panel, el mando lo hace directamente: no ve
    // el panel. La letra cambia el cuerpo de un texto que fluye y, en una página
    // que se pinta como imagen (PDF, cómic), la amplía.
    if (id === 'modo-de-lectura') {
      const nombres = MODOS_DE_LECTURA.map((m) => m.nombre);
      return alComponer?.('modo', siguienteModo(composicion.modo, nombres));
    }
    if (id === 'letra-mayor' || id === 'letra-menor') {
      const direccion = id === 'letra-mayor' ? 1 : -1;
      alComponer?.('cuerpo', cuerpoSiguiente(composicion.cuerpo, direccion));
      return comandoRemoto(direccion === 1 ? 'acercar' : 'alejar');
    }
    // Terminar la voz quita también al narrador; `voz` solo pausa.
    if (id === 'cerrar-voz') {
      narrador.parar();
      audio?.parar();
      return;
    }
    const comando = comandosDisponibles(sesion.capabilities).find((c) => c.id === id);
    if (!comando) return;
    // La tecla de la voz abre su panel para elegir voz y velocidad; el mando no
    // ve el panel, así que hace lo que hace su botón: empezar, pausar o seguir.
    if (id === 'voz') {
      if (audio?.preparado && vozAqui === 'parada') audio.alternar();
      else narrar();
      return;
    }
    if (comando.necesitaSeleccion && rango === null) return;
    if (comando.soloConIa && !hayIa) return;
    ejecutarComando(comando);
  }

  function irAProgresion(progresion: number): void {
    const donde = Math.min(1, Math.max(0, progresion));
    const empieza = (i: number) => recursos[i]?.locations.totalProgression ?? 1;
    // El último que empieza ahí o antes, y dentro de él la parte que toca.
    const cual = recursos.findLastIndex((_, i) => empieza(i) <= donde);
    const trozo = recursos[cual];
    if (trozo) {
      const largo = empieza(cual + 1) - empieza(cual);
      void irA(trozo, largo > 0 ? (donde - empieza(cual)) / largo : 0);
      return;
    }
    // En un documento de páginas, la que cae a esa altura.
    if (indice.length === 0) return;
    const n = Math.min(indice.length - 1, Math.floor(progresion * indice.length));
    const destino = indice[n]?.locator;
    if (destino) void irA(destino);
  }

  export function ordenRemota(orden: RemoteOrder): void {
    switch (orden.tipo) {
      case 'comando':
        comandoRemoto(orden.id);
        return;
      case 'irAlLocator':
        void irA(orden.locator);
        return;
      case 'irA':
        {
          const pedido = indice[(orden.capitulo ?? 0) - 1]?.locator;
          if (pedido) void irA(pedido);
          else irAProgresion(orden.progresion);
        }
        return;
      case 'desplazar':
        if (!superficie?.desplazar(orden.dy) && Math.abs(orden.dy) > 0) {
          void ejecutar({ tipo: 'pagina', direccion: orden.dy > 0 ? 1 : -1 });
        }
        return;
      case 'avance':
        fijarAvance(orden.velocidad);
        return;
      case 'abrir':
        // Abrir es de la carcasa, que es quien monta el lector.
        return;
    }
  }

  /** La voz, venga de la narración en vivo o de un audio preparado. */
  const vozQueSeOye = $derived.by(() => {
    if (vozAqui !== 'parada' || !audio?.preparado) return vozAqui;
    return audio.sonando ? 'hablando' : 'pausada';
  });

  // Dónde está el lector, para el teléfono que lo maneja. Solo la mitad que
  // recibe el teclado: con la vista dividida, el teléfono maneja esa.
  $effect(() => {
    if (!activo) return;
    const posicion = posicionDe(estado.locator, sesion.navigation.entries, recursos);
    void readerPublishState({
      edicion: sesion.editionId,
      titulo: sesion.title,
      locator: estado.locator,
      progresion: estado.locator.locations.totalProgression ?? null,
      capitulo: capituloVisible,
      capituloNumero: posicion.capituloNumero,
      capitulosTotales: posicion.capitulosTotales,
      paginado: Boolean(composicion?.paginado),
      avance: velocidadDeAvance,
      voz: vozQueSeOye,
      fondoSonoro: false,
      modo: composicion?.modo ?? 'dia',
      inmersivo: estado.inmersivo
    }).catch(() => {
      // Sin servidor encendido no hay a quién contárselo.
    });
  });

  /**
   * Cierra el panel abierto.
   *
   * Existe porque quien pinta los paneles es la carcasa y quien sabe cuál está
   * abierto es el lector, y el estado tiene que ser **uno**. Antes la carcasa
   * guardaba su propia copia y la cerraba por su cuenta: el panel desaparecía y
   * el botón de la barra seguía marcado como abierto, porque el lector no se
   * enteraba. Con esto el aviso va en un sentido —el lector dice qué panel hay—
   * y la orden en el otro.
   */
  export function cerrarPanel() {
    estado = { ...estado, panel: null };
  }

  /**
   * Abre un panel desde fuera.
   *
   * El otro sentido del mismo estado único que documenta `cerrarPanel`. Hace
   * falta para el gesto de señalar una marca en la página: el clic ocurre en la
   * superficie, el panel lo pinta la carcasa, y quién decide cuál está abierto
   * sigue siendo el lector y nadie más.
   */
  export function abrirPanel(cual: PanelDelLector) {
    estado = { ...estado, panel: cual };
  }

  /**
   * Dónde se está y qué hay seleccionado, para estudiar.
   *
   * La selección lleva su locator, que construye el runtime a partir de la cita
   * como en cualquier anotación: es a donde lleva la cita de lo que se genere
   * sobre ella.
   */
  export async function paraEstudiar(): Promise<{
    locator: Locator;
    seleccion: { locator: Locator; texto: string } | null;
  }> {
    const cita = citaSeleccionada(estado);
    if (!cita) return { locator: estado.locator, seleccion: null };
    try {
      const locator = await locatorForSelection(sesion.fileId, cita, antesDeLaCita(estado));
      return { locator: estado.locator, seleccion: { locator, texto: cita } };
    } catch {
      return { locator: estado.locator, seleccion: null };
    }
  }

  /**
   * Desde qué bloque empezaría a leer la voz.
   *
   * El cursor manda si lo hay, porque es una elección explícita de quien navega
   * con el teclado; si no, el primer bloque a la vista. Lo que no puede seguir
   * pasando es empezar por el principio del capítulo: pedir que te lean en la
   * página doce y volver a la uno no se parece a nada que haga un libro.
   */
  /** Si el texto se recoloca. En un PDF o un cómic la página es una imagen. */
  export function fluye(): boolean {
    return !paginasFijas;
  }

  export function bloqueParaNarrar(): number {
    if (estado.cursor >= 0) return estado.cursor;
    return superficie?.bloqueParaNarrar() ?? 0;
  }

  function alPulsarTecla(evento: KeyboardEvent) {
    // La mitad que no manda no escucha. Con los dos lectores atendiendo a
    // `window`, sin esto una sola pulsación movería las dos a la vez.
    if (!activo) return;
    // Lo que ocurre dentro de un campo es del campo, salvo los dos atajos que
    // el registro marca como válidos ahí. Sin esto, escribir una nota
    // dispararía comandos con cada letra.
    if (despachar(evento)) evento.preventDefault();
  }
  /*
   * El modo de lectura, derivado igual que en la superficie: detrás de la barra
   * se pinta lo mismo que detrás del texto, con su brillo y su temperatura, pero
   * **ya calculado** y no con un filtro: ver `fondoFiltrado`.
   */
  const modoDelLibro = $derived(modoPorNombre(composicion?.modo ?? 'dia'));
  const fondoDelLibro = $derived(fondoFiltrado(modoDelLibro));
</script>

<svelte:window onkeydown={alPulsarTecla} />

{#snippet control(comando: Comando)}
  {@const marca = estadoDelComando(comando.id)}
  <!--
    Un botón que abre un panel es una **divulgación**, así que lleva
    `aria-expanded` y no `aria-pressed`. La diferencia no es de vocabulario:
    `Panel` cierra el panel momentáneo al pulsar fuera y deja pasar los controles
    con `aria-expanded`, que son los que ya alternan por su cuenta. Con
    `aria-pressed` el mismo clic abría el panel y lo cerraba a continuación, así
    que ninguno llegaba a verse.

    Y los que no abren panel pero **son un modo puesto** —inmersión, vista
    dividida, trazo, pantalla completa— llevan `aria-pressed`: son una elección
    vigente, no algo desplegado. Antes ninguno decía nada.
  -->
  <IconButton
    etiqueta="{nombreDelComando(comando.id)} ({atajoLegible(comando.atajo, textos().teclas)})"
    expandido={comando.panel ? marca.abierto : undefined}
    activo={marca.esModo ? marca.elegido : undefined}
    funcionando={marca.funcionando}
    onclick={() => ejecutarComando(comando)}
  >
    <Icon nombre={comando.icono} />
  </IconButton>
{/snippet}

<section
  class="nb-lector"
  aria-label={texto('region')}
  style:--nb-libro-fondo-filtrado={fondoDelLibro}
>
  {#if !zonasVisibles(estado).banner}
    <!-- En inmersión no hay barra: el texto se queda solo. -->
  {:else}
    <!--
      Dos barras y no una que crece.

      La de siempre lleva lo que está siempre; la de lo seleccionado aparece **al
      lado** cuando hay algo elegido. Antes entraban en la misma, así que elegir
      una línea alargaba la barra y desplazaba todos los botones justo cuando la
      mano ya iba hacia uno. Se pidió el 2026-09-18.
    -->
    <div class="nb-barras">
      <div class="nb-controles" role="toolbar" aria-label={texto('controles')}>
        {#each familias as familia (familia.grupo)}
          <div class="nb-familia" data-grupo={familia.grupo}>
            {#each familia.comandos as comando (comando.id)}
              {@render control(comando)}
            {/each}
          </div>
        {/each}
      </div>

      {#if familiaDeSeleccion}
        <div
          class="nb-controles nb-controles-seleccion"
          role="toolbar"
          aria-label={texto('controlesDeLoElegido')}
        >
          {#each familiaDeSeleccion.comandos as comando (comando.id)}
            {@render control(comando)}
          {/each}
        </div>
      {/if}
      <h1 class="nb-lector-titulo" title={tituloDeLectura}>{tituloDeLectura}</h1>
    </div>
  {/if}

  {#if sesion.approximate}
    <p class="nb-aviso" role="status">{texto('aproximado')}</p>
  {/if}

  {#if controladoDesde && activo}
    <p class="nb-aviso nb-controlado" role="status">
      {TEXTOS_DEL_LECTOR[idioma()].controladoDesde.replace('{nombre}', controladoDesde)}
      <Button variante="secundario" onclick={() => void mobileReleaseControl()}>
        {TEXTOS_DEL_LECTOR[idioma()].controladoCortar}
      </Button>
    </p>
  {/if}

  {#if omitido}
    <!--
      Lo que el capítulo trae y no se pinta se dice, igual que se dice que un
      escaneado no tiene texto. Quitarlo sin avisar dejaba un hueco que se
      leía como un defecto del libro.
    -->
    <p class="nb-aviso" role="status">{omitido}</p>
  {/if}

  {#if fallo}
    <p class="nb-fallo" role="alert">{fallo}</p>
  {/if}

  <div
    class="nb-lectura"
    bind:this={cajaDeLectura}
    data-narrador={conNarrador ? elNarrador.colocacion : undefined}
    data-esquina={enEsquina ? elNarrador.esquina : undefined}
    data-flotando={flotando || undefined}
  >
    <ReadingSurface
      bind:this={superficie}
      {contenido}
      {tamano}
      {capa}
      cursor={estado.cursor}
      narrado={vozAqui === 'parada' ? -1 : narrador.parrafo}
      frase={fraseQueSuena}
      hueco={huecoDelNarrador}
      sonando={sonandoEn ? desplazamientoDe(sonandoEn, capituloActual) : null}
      rango={estado.libre ? null : rango}
      zoom={estado.zoom ?? 1}
      {composicion}
      {direccionPase}
      alAnimarPase={() => (direccionPase = null)}
      anotaciones={marcasDelCapitulo}
      puntos={puntosDelCapitulo}
      marcada={paginaMarcada(anotaciones, paginaActual)}
      tinta={tintaDelCapituloActual}
      dibujando={estado.dibujando}
      alDibujar={(cita, tinta) => void guardarTrazo(cita, tinta)}
      {alSenalarMarca}
      {alColocarMarcas}
      alCambiarBloques={(bloques: Bloque[]) => (estado = { ...estado, bloques })}
      alDesplazarse={(...aqui) => void anotarDondeSeQuedo(...aqui)}
      alSeleccionarTexto={(desde, hasta, texto, antes) =>
        (estado = seleccionarLibre(estado, desde, hasta, texto, antes))}
      alTocar={(zona) => {
        // Las tres zonas hacen lo mismo que tres comandos que ya existen, y por
        // eso se despachan por su atajo en lugar de duplicar el efecto aquí: si
        // el comando cambia, la zona cambia con él y no se quedan discrepando.
        if (zona === 'izquierda') despachar(pulsacionDe('pagina-anterior'));
        else if (zona === 'derecha') despachar(pulsacionDe('pagina-siguiente'));
        else despachar(pulsacionDe('inmersion'));
      }}
    />
    {#if conNarrador}
      <div
        class="nb-lectura-narrador"
        data-tamano={elNarrador.tamano}
        data-globo={elNarrador.globo || undefined}
        role="presentation"
        bind:offsetWidth={anchoDelNarrador}
        bind:offsetHeight={altoDelNarrador}
        {@attach arrastreDelNarrador}
      >
        {#await import('../narrador/NarradorDelLector.svelte') then { default: ElNarrador }}
          <ElNarrador
            escenario={elNarrador}
            editionId={sesion.editionId}
            {audio}
            frase={fraseQueSuena}
          />
        {/await}
      </div>
    {/if}
  </div>

  {#if !conBarraInferior && zonasVisibles(estado).banner && hayPosicion(posicion)}
    <div class="nb-posicion">
      {#if capituloVisible}
        <span class="nb-posicion-capitulo">{capituloVisible}</span>
      {/if}
      {#if posicion.capituloNumero !== null && posicion.capitulosTotales !== null}
        <span class="nb-posicion-dato">
          {texto('seccion')}
          {posicion.capituloNumero}
          {texto('de')}
          {posicion.capitulosTotales}
        </span>
      {/if}

      <span class="nb-posicion-hueco"></span>

      {#if posicion.pagina !== null}
        <span class="nb-posicion-dato">
          {posicion.paginasTotales !== null
            ? `${texto('pagina')} ${posicion.pagina} ${texto('de')} ${posicion.paginasTotales}`
            : `${texto('pagina')} ${posicion.pagina}`}
        </span>
      {/if}
      {#if posicion.porcentaje !== null}
        <span
          class="nb-posicion-barra"
          role="progressbar"
          aria-label={texto('progreso')}
          aria-valuenow={posicion.porcentaje}
          aria-valuemin={0}
          aria-valuemax={100}
        >
          <span style:width="{posicion.porcentaje}%"></span>
        </span>
        <span class="nb-posicion-dato nb-posicion-cifra">{posicion.porcentaje} %</span>
        {#if loQueQueda}
          <span class="nb-posicion-dato" title={TEXTOS_DEL_LECTOR[idioma()].ritmoAyuda}>
            {loQueQueda}
          </span>
        {/if}
      {/if}
    </div>
  {/if}

  {#if estado.inmersivo && controlesInmersivosVisibles}
    <div class="nb-controles-inmersivos" role="toolbar" aria-label={texto('controles')}>
      {#if capituloVisible}
        <span class="nb-posicion-capitulo">{capituloVisible}</span>
      {/if}
      {#if posicion.porcentaje !== null}
        <span class="nb-posicion-dato nb-posicion-cifra">{posicion.porcentaje} %</span>
      {/if}
      <Button variante="secundario" onclick={() => despachar(pulsacionDe('inmersion'))}>
        {TEXTOS_DE_PANELES[idioma()].barraLectura.salirInmersion}
      </Button>
    </div>
  {/if}

  {#if estado.inmersivo && recordando}
    <!--
      Lo único que flota sobre el texto en inmersión, y solo unos segundos.
      Con movimiento reducido aparece y desaparece sin transición, pero el
      recordatorio sigue estando: es información, no un adorno.
    -->
    <p
      class="nb-recordatorio"
      class:nb-recordatorio-elevado={controlesInmersivosVisibles}
      role="status"
    >
      {#each recordatorio as comando (comando.id)}
        <span>
          <kbd>{atajoLegible(comando.atajo, textos().teclas)}</kbd>
          {nombreDelComando(comando.id)}
        </span>
      {/each}
    </p>
  {/if}

  {#if estado.redaccion}
    <!--
      La nota se escribe aquí, acoplada al pie en modo normal y flotante solo en
      pantalla completa / inmersión.
    -->
    <div class="nb-nota" data-inmersivo={estado.inmersivo} bind:this={cajaDeNota}>
      <p class="nb-cita">{texto('citando')}: {citaSeleccionada(estado)}</p>
      <textarea
        bind:this={campoDeNota}
        class="nb-cuerpo"
        aria-label={texto('nota')}
        value={estado.redaccion.cuerpo}
        oninput={(e) => (estado = redactar(estado, e.currentTarget.value))}></textarea>
      <div class="nb-acciones">
        <Button variante="primario" onclick={() => despachar({ key: 'Enter', ctrlKey: true })}>
          {texto('guardar')}
        </Button>
        <Button onclick={() => despachar({ key: 'Escape' })}>{texto('cancelar')}</Button>
      </div>
    </div>
  {/if}

  <!--
    Región viva para anuncios de posición ("¿Dónde estoy?") accesible para
    lectores de pantalla.
  -->
  <p class="nb-anuncio" role="status" aria-live="polite" aria-atomic="true">
    {anuncioDondeEstoy}
  </p>
</section>

<style>
  /*
   * La sección entera lleva el fondo del modo de lectura, y no solo la superficie:
   * con la barra sobre el color de la aplicación, la página quedaba cortada por
   * una franja de otro color encima del texto.
   */
  /*
   * Detrás de la barra va el fondo del modo de lectura, y no el de la aplicación:
   * con la barra sobre otro color, la página quedaba cortada por una franja
   * encima del texto. Va en una capa aparte porque la superficie aplica al fondo
   * el brillo y la temperatura del modo con un filtro, y el filtro no se puede
   * poner en la sección sin alterar también la barra.
   *
   * **Sin `filter`.** Lo llevaba, y con él abrir cualquier panel del
   * lector costaba 90-110 ms en WebKitGTK contra 30: el panel se apoya encima y el
   * motor volvía a filtrar el fondo entero. Como es un color liso, el color filtrado
   * se calcula una vez en `fondoFiltrado`.
   */
  .nb-lector {
    position: relative;
    isolation: isolate;
    display: flex;
    flex-direction: column;
    height: 100%;
    min-height: 0;
  }

  .nb-lector::before {
    content: '';
    position: absolute;
    inset: 0;
    z-index: -1;
    background: var(--nb-libro-fondo-filtrado, var(--m3c-surface-container-low));
    pointer-events: none;
  }

  /* El libro y, si sale, el narrador a su lado: nunca encima del texto. */
  .nb-lectura {
    position: relative;
    display: grid;
    grid-template: minmax(0, 1fr) / minmax(0, 1fr);
    flex: 1 1 0;
    min-height: 0;
    container-type: size;
  }

  .nb-lectura[data-narrador='derecha'] {
    grid-template-columns: minmax(0, 1fr) minmax(17rem, 44%);
  }

  .nb-lectura[data-narrador='izquierda'] {
    grid-template-columns: minmax(17rem, 44%) minmax(0, 1fr);
  }

  .nb-lectura[data-narrador='izquierda'] .nb-lectura-narrador {
    order: -1;
  }

  /* En una esquina. Sin nada que lo rodee, en su propia franja y del lado elegido. */
  .nb-lectura[data-narrador='cuadro']:not([data-flotando]) {
    grid-template-columns: minmax(0, 1fr) auto;
  }

  .nb-lectura[data-narrador='cuadro'][data-esquina$='izquierda']:not([data-flotando]) {
    grid-template-columns: auto minmax(0, 1fr);
  }

  .nb-lectura[data-esquina$='izquierda']:not([data-flotando]) .nb-lectura-narrador {
    order: -1;
  }

  .nb-lectura-narrador {
    min-width: 0;
    min-height: 0;
  }

  .nb-lectura[data-narrador='completa'] .nb-lectura-narrador {
    position: absolute;
    inset: 0;
    z-index: 5;
  }

  .nb-lectura[data-narrador='cuadro'] .nb-lectura-narrador {
    --ancho: min(18rem, 46cqw);
    --globo: 0rem;
    box-sizing: border-box;
    align-self: end;
    width: var(--ancho);
    height: min(calc(var(--ancho) * 0.74 + var(--globo)), 70cqh);
    margin: var(--nb-space-4);
    overflow: hidden;
    cursor: grab;
    touch-action: none;
    border: 2px solid var(--m3c-outline);
    border-radius: var(--nb-radius-md);
    background: var(--m3c-surface-container-lowest);
    box-shadow: var(--m3-elevation-3);
  }

  .nb-lectura .nb-lectura-narrador[data-tamano='pequeno'] {
    --ancho: min(13rem, 38cqw);
  }

  .nb-lectura .nb-lectura-narrador[data-tamano='grande'] {
    --ancho: min(25rem, 56cqw);
  }

  /* Dos renglones para lo que dice, más un poco de aire. */
  .nb-lectura .nb-lectura-narrador[data-globo] {
    --globo: 3.75rem;
  }

  .nb-lectura[data-esquina^='arriba'] .nb-lectura-narrador {
    align-self: start;
  }

  .nb-lectura[data-flotando] .nb-lectura-narrador {
    position: absolute;
    z-index: 4;
    inset: auto 0 0 auto;
  }

  .nb-lectura[data-flotando][data-esquina='abajo-izquierda'] .nb-lectura-narrador {
    inset: auto auto 0 0;
  }

  .nb-lectura[data-flotando][data-esquina='arriba-derecha'] .nb-lectura-narrador {
    inset: 0 0 auto auto;
  }

  .nb-lectura[data-flotando][data-esquina='arriba-izquierda'] .nb-lectura-narrador {
    inset: 0 auto auto 0;
  }

  .nb-lectura :global(.nb-lectura-narrador[data-arrastrando]) {
    cursor: grabbing;
    opacity: 0.85;
  }

  /*
   * Barra superior acoplada del lector en modo normal: cero píldoras flotantes
   * ni botones tapando el texto.
   */
  .nb-barras {
    position: relative;
    z-index: 20;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--nb-space-2);
    width: 100%;
    padding: var(--nb-space-1) var(--nb-space-3);
    background: var(--m3c-surface-container);
    border-bottom: 1px solid var(--m3c-outline-variant);
  }

  .nb-lector-titulo {
    flex: 1 1 0;
    min-width: 0;
    margin: 0;
    overflow: hidden;
    color: var(--m3c-on-surface-variant);
    font-size: var(--nb-text-sm);
    font-weight: 600;
    text-align: end;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .nb-controles {
    position: relative;
    z-index: 20;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--nb-space-1);
    max-width: 100%;
    padding: var(--nb-space-1) 0;
    background: transparent;
  }

  .nb-controles-seleccion {
    padding: var(--nb-space-1) var(--nb-space-2);
    border-radius: var(--nb-radius-md);
    background: var(--m3c-secondary-container);
  }

  .nb-familia {
    display: flex;
    align-items: center;
    gap: var(--nb-space-1);
  }

  .nb-familia + .nb-familia {
    margin-left: var(--nb-space-1);
    padding-left: var(--nb-space-2);
    border-left: 1px solid var(--m3c-outline-variant);
  }

  .nb-familia[data-grupo='salida'] {
    margin-left: var(--nb-space-1);
  }

  /*
   * Franja inferior acoplada del lector (fuera de pantalla completa): ocupa su
   * propia fila debajo del texto sin flotar ni tapar ninguna línea.
   */
  .nb-posicion {
    position: relative;
    z-index: 10;
    width: 100%;
    display: flex;
    align-items: center;
    gap: var(--nb-space-3);
    padding: var(--nb-space-2) var(--nb-space-4);
    background: var(--m3c-surface-container);
    border-top: 1px solid var(--m3c-outline-variant);
    color: var(--m3c-on-surface-variant);
    font-size: var(--nb-text-xs);
  }

  .nb-controles-inmersivos {
    position: absolute;
    left: 50%;
    bottom: var(--nb-space-5);
    transform: translateX(-50%);
    z-index: 30;
    display: flex;
    align-items: center;
    gap: var(--nb-space-3);
    padding: var(--nb-space-2) var(--nb-space-4);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--nb-radius-full);
    background: var(--m3c-surface-container-high);
    box-shadow: var(--m3-elevation-3);
    color: var(--m3c-on-surface);
  }

  /*
   * No se atenúa en reposo. Lo hacía al 30 %, y el único gesto que la devolvía
   * era el del ratón: quien navega con el teclado no la recuperaba nunca, y
   * mientras tanto leía un contraste por debajo del umbral. Para no competir con
   * el texto ya está su tamaño, su color apagado y estar fuera de la columna.
   */

  .nb-posicion-capitulo {
    min-width: 0;
    max-width: 32ch;
    overflow: hidden;
    color: var(--m3c-on-surface);
    white-space: nowrap;
    text-overflow: ellipsis;
    font-weight: 500;
  }

  .nb-posicion-dato {
    flex: 0 0 auto;
    color: var(--m3c-on-surface-variant);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .nb-posicion-hueco {
    flex: 1 1 auto;
  }

  /*
   * El carril se pinta con el trazo y no con la superficie hundida: sobre el
   * plano elevado de la barra, `surface-sunken` es casi el mismo color, y una
   * barra al cero por ciento se veía como si no hubiera barra.
   */
  .nb-posicion-barra {
    flex: 0 1 12rem;
    height: 4px;
    border-radius: var(--nb-radius-full);
    background: var(--m3c-outline-variant);
    overflow: hidden;
  }

  .nb-posicion-barra span {
    display: block;
    height: 100%;
    background: var(--m3c-primary);
  }

  .nb-posicion-cifra {
    min-width: 4ch;
    text-align: right;
  }

  .nb-aviso,
  .nb-fallo {
    margin: 0;
    padding: var(--nb-space-2) var(--nb-space-3);
    font-size: var(--nb-text-sm);
    color: var(--m3c-on-surface-variant);
    background: var(--m3c-surface-container-highest);
  }

  .nb-fallo {
    color: var(--m3c-error);
  }

  .nb-controlado {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--nb-space-3);
  }

  .nb-recordatorio {
    position: absolute;
    z-index: 31;
    pointer-events: none;
    left: 50%;
    bottom: 24px;
    transform: translateX(-50%);
    display: flex;
    gap: var(--nb-space-4);
    margin: 0;
    padding: var(--nb-space-2) var(--nb-space-4);
    border-radius: var(--nb-radius-md);
    background: var(--m3c-surface-container-high);
    box-shadow: var(--m3-elevation-2);
    color: var(--m3c-on-surface-variant);
    font-size: var(--nb-text-xs);
    white-space: nowrap;
    animation: nb-aparecer 0.2s cubic-bezier(0.2, 0, 0, 1);
  }

  /* Con los controles inmersivos visibles abajo, el recordatorio sube a su propia
     banda: nunca comparten coordenadas ni se tapan. */
  .nb-recordatorio.nb-recordatorio-elevado {
    bottom: calc(var(--nb-space-5) + 4.5rem);
  }

  .nb-recordatorio span {
    display: flex;
    align-items: center;
    gap: var(--nb-space-1);
  }

  .nb-recordatorio kbd {
    padding: 0 var(--nb-space-1);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--nb-radius-xs);
    color: var(--m3c-on-surface-variant);
    font-family: monospace;
    font-size: var(--nb-text-xs);
  }

  @keyframes nb-aparecer {
    from {
      opacity: 0;
      transform: translate(-50%, 8px);
    }
    to {
      opacity: 1;
      transform: translate(-50%, 0);
    }
  }

  .nb-nota {
    position: relative;
    z-index: 30;
    width: 100%;
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-3);
    padding: var(--nb-space-4);
    background: var(--m3c-surface-container-high);
    border-top: 1px solid var(--m3c-outline-variant);
  }

  .nb-nota[data-inmersivo='true'] {
    position: absolute;
    bottom: var(--nb-space-4);
    left: 50%;
    transform: translateX(-50%);
    width: min(calc(100% - 2 * var(--nb-space-4)), 40rem);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--nb-radius-lg);
    box-shadow: var(--m3-elevation-3);
    animation: nb-nota-subir 0.2s cubic-bezier(0.2, 0, 0, 1);
  }

  @keyframes nb-nota-subir {
    from {
      opacity: 0;
      transform: translate(-50%, 10%);
    }
    to {
      opacity: 1;
      transform: translate(-50%, 0);
    }
  }

  .nb-cita {
    margin: 0;
    font-size: var(--nb-text-sm);
    color: var(--m3c-on-surface-variant);
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
    padding-left: var(--nb-space-2);
    border-left: 2px solid var(--m3c-primary);
  }

  .nb-cuerpo {
    min-height: 5rem;
    padding: var(--nb-space-3);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--nb-radius-md);
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-on-surface);
    font-family: var(--nb-font-ui);
    font-size: var(--nb-text-md);
    resize: vertical;
    transition: none;
  }

  .nb-cuerpo:focus-visible {
    border-color: var(--m3c-primary);
  }

  .nb-acciones {
    display: flex;
    justify-content: flex-end;
    gap: var(--nb-space-2);
  }

  /*
   * Fuera de la vista pero disponible para el lector de pantalla. No se usa
   * `display: none`, que lo dejaría también fuera del árbol de accesibilidad.
   */
  .nb-anuncio {
    position: absolute;
    width: 1px;
    height: 1px;
    margin: -1px;
    padding: 0;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
</style>
