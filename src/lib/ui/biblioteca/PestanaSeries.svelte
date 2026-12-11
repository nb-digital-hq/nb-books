<!--
  @component
  Pestaña de Series dentro de la Biblioteca (estilo NB Sound): búsqueda paginada en SQL
  y tarjetas con portada representativa servida vía `portada://`.
-->
<script lang="ts" module>
  import type { Shelf } from '$lib/bindings';

  const CACHE_SERIES = new Map<string, Shelf[]>();
  let CACHE_PORTADAS_SERIES: Record<string, string> = {};
</script>

<script lang="ts">
  import { urlPortada } from '$core/ipc';
  import { versionDePortada } from '$core/portadas.svelte';
  import { untrack } from 'svelte';
  import { idioma } from '$lib/i18n';
  import type { SeriesCover, ShelfPage, ShelfQuery } from '$lib/bindings';

  import Icon from '../Icon.svelte';
  import EmptyState from '../vistas/EmptyState.svelte';
  import Cover from '../vistas/Cover.svelte';

  interface Props {
    recarga?: number;
    cargar: (query: ShelfQuery) => Promise<ShelfPage>;
    cargarPortadas: (keys: string[]) => Promise<SeriesCover[]>;
    alElegir: (serie: Shelf) => void;
    t: Readonly<Record<string, string>>;
  }

  let { cargar, cargarPortadas, alElegir, t, recarga = 0 }: Props = $props();

  const cifra = $derived(new Intl.NumberFormat(idioma()));
  const claveCache = (texto: string) => `${recarga}|${texto}`;
  const inicial = untrack(() => CACHE_SERIES.get(claveCache('')));
  let busqueda = $state('');
  let busquedaAplicada = $state('');
  let series = $state<Shelf[]>(inicial ?? []);
  let portadas = $state<Record<string, string>>({ ...CACHE_PORTADAS_SERIES });
  let cargando = $state(!inicial);
  let haCargado = $state(Boolean(inicial));
  let error = $state(false);
  let turno = 0;
  let temporizador: ReturnType<typeof setTimeout> | undefined;

  $effect(() => {
    clearTimeout(temporizador);
    const actual = busqueda;
    temporizador = setTimeout(() => {
      busquedaAplicada = actual.trim();
    }, 180);
    return () => clearTimeout(temporizador);
  });

  async function refrescar(texto: string) {
    const id = ++turno;
    const enCache = CACHE_SERIES.get(claveCache(texto));
    if (enCache) {
      series = enCache;
      portadas = { ...CACHE_PORTADAS_SERIES };
      haCargado = true;
      cargando = false;
      return;
    } else if (!haCargado) {
      cargando = true;
    }
    error = false;
    try {
      const pagina = await cargar({ kind: 'series', search: texto, limit: 120 });
      if (id !== turno) return;
      const claves = pagina.shelves.map((s) => s.key).slice(0, 120);
      const mapa = claves.length > 0 ? await cargarPortadas(claves).catch(() => []) : [];
      if (id !== turno) return;

      const siguiente: Record<string, string> = {};
      for (const entrada of mapa) {
        siguiente[entrada.series] = entrada.editionId;
      }
      if (CACHE_SERIES.size >= 8) CACHE_SERIES.delete(CACHE_SERIES.keys().next().value ?? '');
      CACHE_SERIES.set(claveCache(texto), pagina.shelves);
      CACHE_PORTADAS_SERIES = { ...CACHE_PORTADAS_SERIES, ...siguiente };
      series = pagina.shelves;
      portadas = { ...CACHE_PORTADAS_SERIES };
      haCargado = true;
      cargando = false;
    } catch {
      if (id !== turno) return;
      error = true;
      cargando = false;
    }
  }

  $effect(() => {
    void refrescar(busquedaAplicada);
    return () => {
      turno += 1;
    };
  });

  function etiquetaObras(n: number): string {
    return n === 1
      ? (t.unaObra ?? '1 obra')
      : (t.variasObras ?? '{n} obras').replace('{n}', cifra.format(n));
  }
</script>

<div class="nb-subvista">
  <div class="nb-subvista-barra">
    <label class="nb-filtro-buscar">
      <Icon nombre="buscar" tamano={16} />
      <input
        type="search"
        placeholder={t.buscarSerie ?? 'Filtrar series'}
        aria-label={t.buscarSerie ?? 'Filtrar series'}
        autocomplete="off"
        spellcheck="false"
        bind:value={busqueda}
      />
    </label>
  </div>

  {#if error}
    <EmptyState icono="advertencia" mensaje={t.error ?? 'No se pudo leer'} />
  {:else if !haCargado && cargando}
    <div class="nb-subvista-estado" role="status">{t.cargando ?? 'Cargando'}…</div>
  {:else if series.length === 0}
    <EmptyState
      icono="estanteria"
      mensaje={busquedaAplicada ? (t.sinResultados ?? 'Sin resultados') : (t.sinSeries ?? '')}
    />
  {:else}
    <ul class="nb-rejilla-tarjetas">
      {#each series as serie (serie.key)}
        {@const editionId = portadas[serie.key]}
        <li>
          <button type="button" class="nb-tarjeta-entidad" onclick={() => alElegir(serie)}>
            <Cover
              titulo={serie.label}
              autor={etiquetaObras(serie.count)}
              imagen={editionId
                ? urlPortada('libro', editionId, 400, versionDePortada(editionId))
                : null}
              fluida
            />
            <span class="nb-entidad-titulo" title={serie.label}>{serie.label}</span>
            <span class="nb-entidad-meta">{etiquetaObras(serie.count)}</span>
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .nb-subvista {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-4);
    min-height: 0;
  }

  .nb-subvista-barra {
    display: flex;
    align-items: center;
    gap: var(--nb-space-3);
    flex-wrap: wrap;
  }

  .nb-filtro-buscar {
    display: flex;
    align-items: center;
    gap: var(--nb-space-2);
    flex: 0 1 20rem;
    padding: 0 var(--nb-space-3);
    min-height: 2.25rem;
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--nb-radio-busqueda);
    background: var(--m3c-surface-container-low);
    color: var(--m3c-on-surface-variant);
  }

  .nb-filtro-buscar input {
    width: 100%;
    border: none;
    background: transparent;
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--nb-text-sm);
  }

  .nb-subvista-estado {
    padding: var(--nb-space-6);
    color: var(--m3c-on-surface-variant);
    text-align: center;
  }

  .nb-rejilla-tarjetas {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(10.5rem, 1fr));
    gap: var(--nb-space-4);
  }

  .nb-tarjeta-entidad {
    width: 100%;
    display: flex;
    flex-direction: column;
    align-items: stretch;
    gap: var(--nb-space-2);
    padding: var(--nb-space-2);
    border: 1px solid transparent;
    border-radius: var(--nb-radius-md);
    background: transparent;
    color: var(--m3c-on-surface);
    text-align: left;
    cursor: pointer;
    font: inherit;
    transition: background-color var(--nb-motion-fast) var(--nb-easing-estandar);
  }

  .nb-tarjeta-entidad:hover {
    background: var(--m3c-surface-container-high);
  }

  .nb-tarjeta-entidad:focus-visible {
    outline: 2px solid var(--m3c-primary);
    outline-offset: 2px;
  }

  .nb-entidad-titulo {
    font-weight: 600;
    font-size: var(--nb-text-sm);
    line-height: 1.25;
    display: -webkit-box;
    line-clamp: 2;
    -webkit-line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }

  .nb-entidad-meta {
    font-size: var(--nb-text-xs);
    color: var(--m3c-on-surface-variant);
  }
</style>
