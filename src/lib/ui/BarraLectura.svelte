<!--
  @component
  Barra inferior horizontal de lectura y control para el libro abierto.

  Modelada sobre la barra permanente de NB Sound y adaptada a lectura y voz:
  - Izquierda: mini portada (`portada://`) + título y autor clickables para volver al lector.
  - Centro: controles compactos de lectura en voz alta (anterior, reproducir/pausar,
    siguiente, velocidad) y progreso actual del capítulo/libro.
  - Derecha: continuar lectura, ¿Dónde estoy? / índice, marcador rápido, estudio,
    Preparador de Audiolibros y cierre explícito del libro.
-->
<script lang="ts">
  import { urlPortada } from '$core/ipc';
  import { versionDePortada } from '$core/portadas.svelte';
  import { porcentajeLeido } from '$core/progreso';
  import { idioma } from '$lib/i18n';
  import { TEXTOS_DE_PANELES } from '$lib/i18n/locales/paneles';

  import Icon from './Icon.svelte';
  import MenuSelector from './MenuSelector.svelte';
  import Cover from './vistas/Cover.svelte';

  interface Props {
    titulo: string;
    autor?: string | null;
    editionId: string;
    tienePortada?: boolean;
    /** Progresión de 0 a 1, o nulo si todavía no hay avance registrado. */
    progreso?: number | null;
    /** Porcentaje entero calculado directamente por el lector activo. */
    porcentajeExplicito?: number | null;
    /** Título del capítulo actual, cuando se conoce. */
    capitulo?: string | null;
    /** Resumen legible (p. ej. página o tiempo restante). */
    detallePosicion?: string | null;
    /** Si el usuario está viendo el lector en este momento. */
    enLector?: boolean;
    /** Si hay lectura en voz alta en curso o preparada. */
    vozActiva?: boolean;
    /** Si la lectura en voz alta está en pausa. */
    vozPausada?: boolean;
    /** Velocidad actual de lectura en palabras por minuto. */
    velocidadLectura?: number;
    alAbrirLector: () => void;
    alAbrirIndice: () => void;
    alAbrirEstudio: () => void;
    alCrearMarcador: () => void;
    alAlternarVoz: () => void;
    alRetrocederVoz?: () => void;
    alAvanzarVoz?: () => void;
    alCambiarVelocidad: (ppm: number) => void;
    alAbrirAudiolibros: () => void;
    alCerrarLibro: () => void;
  }

  let {
    titulo,
    autor = null,
    editionId,
    tienePortada = false,
    progreso = null,
    porcentajeExplicito = null,
    capitulo = null,
    detallePosicion = null,
    enLector = false,
    vozActiva = false,
    vozPausada = false,
    velocidadLectura = 180,
    alAbrirLector,
    alAbrirIndice,
    alAbrirEstudio,
    alCrearMarcador,
    alAlternarVoz,
    alRetrocederVoz,
    alAvanzarVoz,
    alCambiarVelocidad,
    alAbrirAudiolibros,
    alCerrarLibro
  }: Props = $props();

  const t = $derived(TEXTOS_DE_PANELES[idioma()].barraLectura);
  const porcentaje = $derived(
    porcentajeExplicito !== null
      ? porcentajeExplicito
      : progreso !== null
        ? porcentajeLeido(progreso)
        : 0
  );
  const reproduciendoVoz = $derived(vozActiva && !vozPausada);

  /** En palabras por minuto, que es lo que pide la voz: 180 es la velocidad natural. */
  const VELOCIDADES = $derived.by(() => {
    const cifra = new Intl.NumberFormat(idioma(), { maximumFractionDigits: 2 });
    return [135, 180, 225, 270, 315, 360].map((valor) => ({
      valor,
      etiqueta: `${cifra.format(valor / 180)}x`
    }));
  });

  const velocidadCercana = $derived.by(() => {
    let mejor = 180;
    let distancia = Number.POSITIVE_INFINITY;
    for (const opcion of VELOCIDADES) {
      const d = Math.abs(opcion.valor - velocidadLectura);
      if (d < distancia) {
        distancia = d;
        mejor = opcion.valor;
      }
    }
    return mejor;
  });
</script>

<section class="nb-barra-lectura" aria-label={t.region}>
  <div class="nb-barra-fila">
    <div class="nb-barra-libro">
      <button
        type="button"
        class="nb-barra-identidad"
        onclick={alAbrirLector}
        aria-label={`${t.volverAlLector}: ${titulo}`}
        title={t.volverAlLector}
      >
        <span class="nb-barra-portada"
          ><Cover
            {titulo}
            autor={null}
            imagen={tienePortada
              ? urlPortada('libro', editionId, 96, versionDePortada(editionId))
              : null}
            ancho={38}
          /></span
        >
        <span class="nb-barra-meta">
          <span class="nb-barra-titulo">{titulo}</span>
          {#if autor}
            <span class="nb-barra-autor">{autor}</span>
          {:else if capitulo}
            <span class="nb-barra-autor">{capitulo}</span>
          {/if}
        </span>
      </button>
    </div>

    <div class="nb-barra-centro">
      <div class="nb-barra-controles">
        <button
          type="button"
          class="nb-barra-btn"
          onclick={alRetrocederVoz ?? alAbrirLector}
          disabled={!alRetrocederVoz}
          aria-label={t.fragmentoAnterior}
          title={t.fragmentoAnterior}
        >
          <Icon nombre="anterior" tamano={18} />
        </button>

        <button
          type="button"
          class="nb-barra-btn nb-barra-btn-principal"
          onclick={alAlternarVoz}
          aria-label={reproduciendoVoz ? t.pausarVoz : t.reproducirVoz}
          title={reproduciendoVoz ? t.pausarVoz : t.reproducirVoz}
          aria-pressed={reproduciendoVoz}
        >
          <Icon nombre={reproduciendoVoz ? 'pausa' : 'reproducir'} tamano={18} />
        </button>

        <button
          type="button"
          class="nb-barra-btn"
          onclick={alAvanzarVoz ?? alAbrirLector}
          disabled={!alAvanzarVoz}
          aria-label={t.fragmentoSiguiente}
          title={t.fragmentoSiguiente}
        >
          <Icon nombre="siguiente" tamano={18} />
        </button>
      </div>

      <div class="nb-barra-progreso-fila">
        <span class="nb-barra-progreso-texto">
          {#if capitulo && detallePosicion !== capitulo && !detallePosicion?.startsWith(`${capitulo} `)}
            <span class="nb-barra-capitulo">{capitulo}</span>
          {/if}
          {#if detallePosicion}
            <span class="nb-barra-detalle">{detallePosicion}</span>
          {/if}
        </span>
        <span
          class="nb-barra-carril"
          role="progressbar"
          aria-label={t.progreso}
          aria-valuenow={porcentaje}
          aria-valuemin={0}
          aria-valuemax={100}
        >
          <span class="nb-barra-relleno" style:width="{porcentaje}%"></span>
        </span>
        <span class="nb-barra-porcentaje">{porcentaje} %</span>
      </div>
    </div>

    <div class="nb-barra-acciones">
      <!-- La velocidad vive con las acciones: junto a los controles empujaba el
         botón de reproducir fuera del centro de la barra. -->
      <MenuSelector
        opciones={VELOCIDADES}
        valor={velocidadCercana}
        onchange={(v) => alCambiarVelocidad(Number(v))}
        ariaLabel={t.velocidadVoz}
        compacto
        alineacion="derecha"
      />
      {#if !enLector}
        <button
          type="button"
          class="nb-barra-accion-primaria"
          onclick={alAbrirLector}
          aria-label={t.continuarLectura}
          title={t.continuarLectura}
        >
          <Icon nombre="lector" tamano={18} />
          <span class="nb-barra-accion-texto">{t.continuarLectura}</span>
        </button>
      {/if}

      <button
        type="button"
        class="nb-barra-btn"
        onclick={alAbrirIndice}
        aria-label={t.dondeEstoy}
        title={t.dondeEstoy}
      >
        <Icon nombre="indice" tamano={18} />
      </button>

      <button
        type="button"
        class="nb-barra-btn"
        onclick={alCrearMarcador}
        aria-label={t.marcadorRapido}
        title={t.marcadorRapido}
      >
        <Icon nombre="marcador" tamano={18} />
      </button>

      <button
        type="button"
        class="nb-barra-btn"
        onclick={alAbrirEstudio}
        aria-label={t.estudio}
        title={t.estudio}
      >
        <Icon nombre="estudio" tamano={18} />
      </button>

      <button
        type="button"
        class="nb-barra-btn"
        onclick={alAbrirAudiolibros}
        aria-label={t.audiolibros}
        title={t.audiolibros}
      >
        <Icon nombre="fondoSonoro" tamano={18} />
      </button>

      <button
        type="button"
        class="nb-barra-btn nb-barra-btn-cerrar"
        onclick={alCerrarLibro}
        aria-label={t.cerrarLibro}
        title={t.cerrarLibro}
      >
        <Icon nombre="cerrar" tamano={18} />
      </button>
    </div>
  </div>
</section>

<style>
  /*
   * Tres columnas con los lados iguales: así el centro de la barra es el centro de
   * la ventana y el botón de reproducir queda en él, como en la barra de NB Sound.
   * Cada lado mide como poco lo que sus botones: con menos, se montaban sobre los del
   * centro. Lo que cede al estrecharse la ventana está al final de esta hoja.
   */
  .nb-barra-fila {
    display: grid;
    grid-template-columns: minmax(25rem, 1fr) minmax(10rem, 38rem) minmax(25rem, 1fr);
    align-items: center;
    gap: var(--nb-space-4);
    min-height: var(--nb-barra-lectura-alto);
    padding: 0 var(--nb-space-4);
  }

  .nb-barra-lectura {
    container-type: inline-size;
    background: var(--m3c-surface-container-low);
    border-top: 1px solid var(--m3c-outline-variant);
    color: var(--m3c-on-surface);
  }

  .nb-barra-libro {
    min-width: 0;
    justify-self: start;
    max-width: 100%;
  }

  .nb-barra-identidad {
    display: flex;
    align-items: center;
    gap: var(--nb-space-3);
    max-width: 100%;
    padding: 0;
    border: none;
    border-radius: var(--nb-radius-md);
    background: transparent;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
    transition: background var(--nb-motion-fast) var(--nb-easing);
  }

  .nb-barra-identidad:hover {
    background: var(--m3c-surface-container-high);
  }

  /* Solo la portada, con su proporción de libro: sin caja cuadrada detrás. */
  .nb-barra-portada {
    display: flex;
    flex: 0 0 auto;
  }

  .nb-barra-meta {
    display: flex;
    flex-direction: column;
    min-width: 0;
    gap: 2px;
  }

  .nb-barra-titulo {
    font-size: var(--nb-text-md);
    font-weight: 600;
    color: var(--m3c-on-surface);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .nb-barra-autor {
    font-size: var(--nb-text-sm);
    color: var(--m3c-on-surface-variant);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .nb-barra-centro {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--nb-space-1);
    min-width: 0;
  }

  .nb-barra-controles {
    display: flex;
    align-items: center;
    gap: var(--nb-space-2);
  }

  /*
   * Lo escrito a cada lado del carril va en columnas iguales: el carril queda
   * centrado bajo los controles aunque «Capítulo 3 de 12» sea más largo que «6 %».
   */
  .nb-barra-progreso-fila {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(8rem, 3fr) minmax(0, 1fr);
    align-items: center;
    gap: var(--nb-space-2);
    width: 100%;
    min-width: 0;
  }

  .nb-barra-progreso-texto {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: var(--nb-space-2);
    min-width: 0;
    font-size: var(--nb-text-xs);
    color: var(--m3c-on-surface-variant);
  }

  .nb-barra-capitulo,
  .nb-barra-detalle {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .nb-barra-carril {
    min-width: 0;
    height: 4px;
    border-radius: var(--nb-radius-full);
    background: var(--m3c-surface-container-highest);
    overflow: hidden;
  }

  .nb-barra-relleno {
    display: block;
    height: 100%;
    background: var(--m3c-primary);
  }

  .nb-barra-porcentaje {
    justify-self: start;
    font-size: var(--nb-text-xs);
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    color: var(--m3c-on-surface-variant);
  }

  .nb-barra-acciones {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    justify-self: end;
    gap: var(--nb-space-1);
    min-width: 0;
  }

  .nb-barra-btn {
    display: grid;
    place-items: center;
    width: 2.25rem;
    height: 2.25rem;
    padding: 0;
    border: none;
    border-radius: var(--nb-radio-control);
    background: transparent;
    color: var(--m3c-on-surface-variant);
    cursor: pointer;
    transition:
      background var(--nb-motion-fast) var(--nb-easing),
      color var(--nb-motion-fast) var(--nb-easing);
  }

  .nb-barra-btn:hover:not(:disabled) {
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface);
  }

  .nb-barra-btn:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }

  .nb-barra-btn-principal {
    width: 2.75rem;
    height: 2.75rem;
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }

  .nb-barra-btn-principal:hover:not(:disabled) {
    background: var(--m3c-primary-container);
    color: var(--m3c-on-primary-container);
  }

  .nb-barra-btn-cerrar:hover:not(:disabled) {
    background: var(--m3c-error-container, var(--m3c-surface-container-high));
    color: var(--m3c-on-error-container, var(--m3c-error));
  }

  .nb-barra-accion-primaria {
    display: inline-flex;
    align-items: center;
    gap: var(--nb-space-2);
    height: 2.25rem;
    padding: 0 var(--nb-space-3);
    border: none;
    border-radius: var(--nb-radio-control);
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
    font: inherit;
    font-size: var(--nb-text-xs);
    font-weight: 600;
    white-space: nowrap;
    cursor: pointer;
    transition: background var(--nb-motion-fast) var(--nb-easing);
  }

  .nb-barra-accion-primaria:hover {
    background: var(--m3c-primary-container);
    color: var(--m3c-on-primary-container);
  }

  .nb-barra-accion-texto {
    line-height: 1;
  }

  /* En un centro estrecho, columnas iguales a los lados recortaban «Capítulo 3 de 12». */
  @container (max-width: 84rem) {
    .nb-barra-progreso-fila {
      grid-template-columns: fit-content(45%) minmax(3rem, 1fr) auto;
    }
  }

  /* Sin sitio para el rótulo, «Continuar lectura» queda en su icono, con su nombre al pasar. */
  @container (max-width: 64rem) {
    .nb-barra-fila {
      grid-template-columns: minmax(20.5rem, 1fr) minmax(10rem, 38rem) minmax(20.5rem, 1fr);
    }

    .nb-barra-accion-texto {
      display: none;
    }

    .nb-barra-accion-primaria {
      padding: 0 var(--nb-space-2);
    }
  }

  @container (max-width: 54rem) {
    .nb-barra-fila {
      grid-template-columns: minmax(0, 1fr) minmax(9rem, 1.5fr) auto;
    }
  }

  @container (max-width: 46rem) {
    .nb-barra-fila {
      grid-template-columns: auto minmax(0, 1fr) auto;
      gap: var(--nb-space-2);
    }

    .nb-barra-meta,
    .nb-barra-progreso-texto {
      display: none;
    }

    .nb-barra-progreso-fila {
      grid-template-columns: minmax(0, 1fr) auto;
    }
  }
</style>
