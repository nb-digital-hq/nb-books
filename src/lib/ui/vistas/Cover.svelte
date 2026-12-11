<!--
  @component
  La portada de una obra. Sin imagen muestra una cubierta tipográfica. Las revisiones
  se intercambian tras decodificar, conservando la anterior durante la espera.

  Contrato: docs/design/ui-conventions.md.
-->
<script lang="ts" module>
  const PORTADAS_CARGADAS = new Map<string, HTMLImageElement>();
  const MAX_PORTADAS = 48;
</script>

<script lang="ts">
  import { untrack } from 'svelte';
  import { porcentajeLeido } from '$core/progreso';

  interface Props {
    titulo: string;
    autor?: string | null;
    /** URL de la portada real (`portada://`), si la edición tiene una. */
    imagen?: string | null;
    /** Ancho en píxeles. El alto sale de la proporción de un libro. */
    ancho?: number;
    /** La portada ocupa el ancho de su hueco en lugar de uno fijo. */
    fluida?: boolean;
    /** Progresión de 0 a 1, o nulo si no se ha empezado. */
    progreso?: number | null;
  }

  let {
    titulo,
    autor = null,
    imagen = null,
    ancho = 150,
    fluida = false,
    progreso = null
  }: Props = $props();

  let imagenPintada = $state<string | null>(
    untrack(() => (imagen && PORTADAS_CARGADAS.has(imagen) ? imagen : null))
  );
  let rota = $state(false);

  $effect(() => {
    const url = imagen;
    let vigente = true;
    rota = false;
    if (!url) {
      imagenPintada = null;
      return;
    }
    if (PORTADAS_CARGADAS.has(url)) {
      imagenPintada = url;
      return;
    }
    if (imagenPintada?.split('?')[0] !== url.split('?')[0]) imagenPintada = null;
    const siguiente = new Image();
    siguiente.src = url;
    void siguiente
      .decode()
      .then(() => {
        if (!vigente) return;
        if (PORTADAS_CARGADAS.size >= MAX_PORTADAS) {
          PORTADAS_CARGADAS.delete(PORTADAS_CARGADAS.keys().next().value ?? '');
        }
        PORTADAS_CARGADAS.set(url, siguiente);
        imagenPintada = url;
      })
      .catch(() => {
        if (vigente && !imagenPintada) rota = true;
      });
    return () => {
      vigente = false;
    };
  });

  /**
   * Tono derivado del título con FNV-1a y ángulo dorado: determinista y bien
   * repartido entre títulos cercanos.
   */
  const tono = $derived.by(() => {
    let hash = 0x811c9dc5;
    for (let i = 0; i < titulo.length; i += 1) {
      hash ^= titulo.charCodeAt(i);
      hash = Math.imul(hash, 0x01000193) >>> 0;
    }
    return Math.round(((hash % 997) * 137.508) % 360);
  });

  const compacta = $derived(!fluida && ancho < 60);
  const mostrarImagen = $derived(Boolean(imagen) && !rota);
</script>

<div
  class="nb-portada"
  style:width={fluida ? null : `${ancho}px`}
  style:--ancho={ancho}
  style:--nb-portada-tono={tono}
  data-fluida={fluida}
  data-generada={!mostrarImagen}
>
  {#if !mostrarImagen}
    <span class="nb-lomo" aria-hidden="true"></span>
    {#if !compacta}
      <span class="nb-portada-texto">
        <span class="nb-portada-titulo">{titulo}</span>
        {#if autor}
          <span class="nb-portada-autor">{autor}</span>
        {/if}
      </span>
    {/if}
  {/if}

  {#if mostrarImagen && imagenPintada}
    <img
      class="nb-portada-img"
      src={imagenPintada}
      alt=""
      width="400"
      height="600"
      draggable="false"
      decoding="sync"
    />
  {/if}

  {#if progreso !== null && progreso > 0}
    <span class="nb-portada-progreso" aria-hidden="true">
      <span style:width="{porcentajeLeido(progreso)}%"></span>
    </span>
  {/if}
</div>

<style>
  .nb-portada {
    position: relative;
    aspect-ratio: 2 / 3;
    border-radius: var(--nb-radius-sm);
    overflow: hidden;
    background: var(--m3c-surface-container);
    flex-shrink: 0;
    box-shadow: var(--m3-elevation-2);
    container-type: inline-size;
  }

  .nb-portada[data-fluida='true'] {
    width: 100%;
  }

  .nb-portada[data-fluida='true'] .nb-portada-titulo {
    font-size: clamp(0.9rem, 9cqw, 1.35rem);
  }

  .nb-portada[data-fluida='true'] .nb-portada-autor {
    font-size: clamp(0.6rem, 5.2cqw, 0.85rem);
  }

  .nb-portada-img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
    opacity: 1;
  }

  .nb-lomo {
    position: absolute;
    inset: 0 auto 0 0;
    width: 6%;
    min-width: 4px;
    background: var(--nb-portada-lomo, var(--m3c-outline-variant));
  }

  .nb-portada-texto {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: 0.5em;
    padding: 10% 9% 10% 14%;
    color: var(--nb-portada-texto, var(--m3c-on-surface));
  }

  .nb-portada-titulo {
    font-family: var(--nb-font-lectura);
    font-size: clamp(0.55rem, 13cqw, var(--nb-text-lg));
    font-weight: 600;
    line-height: 1.25;
    overflow-wrap: anywhere;
    display: -webkit-box;
    -webkit-line-clamp: 4;
    line-clamp: 4;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }

  .nb-portada-autor {
    padding-top: 0.5em;
    border-top: 1px solid currentcolor;
    font-size: var(--nb-text-sm);
    letter-spacing: 0.03em;
    opacity: 0.85;
    min-width: 0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .nb-portada-progreso {
    position: absolute;
    inset: auto 0 0 0;
    z-index: 2;
    height: 3px;
    background: color-mix(in srgb, var(--m3c-shadow) 10%, transparent);
  }

  .nb-portada-progreso span {
    display: block;
    height: 100%;
    background: var(--m3c-primary);
  }
</style>
