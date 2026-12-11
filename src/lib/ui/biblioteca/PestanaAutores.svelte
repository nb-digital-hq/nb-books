<!--
  @component
  Pestaña de Autores en la Biblioteca (estilo NB Sound + retratos de NB Books Mobile):
  retratos circulares servidos vía `portada://autor/<id>/200` con inicial de respaldo
  sin parpadeos ni diálogos modales de permiso.
-->
<script lang="ts" module>
  import type { AuthorPhoto, Shelf } from '$lib/bindings';

  const CACHE_AUTORES = new Map<string, Shelf[]>();
  let CACHE_FOTOS: Record<string, AuthorPhoto> = {};
  let CACHE_REVISIONES: Record<string, number> = {};
  let REVISION_FOTOS: number | null = null;
  let CACHE_NECESITA_PERMISO = false;
</script>

<script lang="ts">
  import { urlPortada } from '$core/ipc';
  import { untrack } from 'svelte';
  import { idioma } from '$lib/i18n';
  import type { AuthorPhotosLookup, ShelfPage, ShelfQuery } from '$lib/bindings';

  import Button from '../Button.svelte';
  import Icon from '../Icon.svelte';
  import EmptyState from '../vistas/EmptyState.svelte';

  interface Props {
    recarga?: number;
    cargar: (query: ShelfQuery) => Promise<ShelfPage>;
    buscarFotos: (names: string[], language: string) => Promise<AuthorPhotosLookup>;
    alAbrirAjustes?: () => void;
    alActivarFotos?: () => Promise<void>;
    alElegir: (autor: Shelf) => void;
    t: Readonly<Record<string, string>>;
  }

  let {
    cargar,
    buscarFotos,
    alAbrirAjustes,
    alActivarFotos,
    alElegir,
    t,
    recarga = 0
  }: Props = $props();
  let activando = $state(false);

  async function activarFotos() {
    if (!alActivarFotos || activando) return;
    activando = true;
    try {
      await alActivarFotos();
      // Lo que se resolvió sin permiso se vuelve a pedir ahora mismo.
      CACHE_FOTOS = {};
      CACHE_NECESITA_PERMISO = false;
      necesitaPermiso = false;
      fotos = {};
      rotos = {};
      void resolverRetratosEnLotes(autores, ++turno);
    } finally {
      activando = false;
    }
  }

  const cifra = $derived(new Intl.NumberFormat(idioma()));
  const claveCache = (texto: string) => `${recarga}|${texto}`;
  const inicial = untrack(() => {
    if (REVISION_FOTOS !== recarga) {
      REVISION_FOTOS = recarga;
      CACHE_FOTOS = {};
      CACHE_NECESITA_PERMISO = false;
    }
    return CACHE_AUTORES.get(claveCache(''));
  });
  let busqueda = $state('');
  let busquedaAplicada = $state('');
  let autores = $state<Shelf[]>(inicial ?? []);
  let fotos = $state<Record<string, AuthorPhoto>>({ ...CACHE_FOTOS });
  let rotos = $state<Record<string, boolean>>({});
  let revisiones = $state<Record<string, number>>({ ...CACHE_REVISIONES });
  let necesitaPermiso = $state(CACHE_NECESITA_PERMISO);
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

  async function resolverRetratosEnLotes(lista: Shelf[], id: number) {
    const pendientes = lista.slice(0, 48).filter((a) => !CACHE_FOTOS[a.label]);
    if (pendientes.length === 0) return;

    const lang = idioma();
    const mapa: Record<string, AuthorPhoto> = {};
    const revDelta: Record<string, number> = {};
    let avisoPermiso = false;

    for (let i = 0; i < pendientes.length; i += 24) {
      const lote = pendientes.slice(i, i + 24).map((a) => a.label);
      if (lote.length === 0) break;
      try {
        const res = await buscarFotos(lote, lang);
        if (id !== turno) return;
        for (const foto of res.photos) {
          const previa = CACHE_FOTOS[foto.name];
          mapa[foto.name] = foto;
          if (foto.hasPhoto && !previa?.hasPhoto) {
            revDelta[foto.authorId] = (CACHE_REVISIONES[foto.authorId] ?? 0) + 1;
          }
        }
        if (res.needsConsent) avisoPermiso = true;
      } catch {
        break;
      }
      if (avisoPermiso) break;
    }

    if (id !== turno) return;
    if (Object.keys(revDelta).length > 0) {
      CACHE_REVISIONES = { ...CACHE_REVISIONES, ...revDelta };
      revisiones = { ...CACHE_REVISIONES };
    }
    if (Object.keys(mapa).length > 0) {
      CACHE_FOTOS = { ...CACHE_FOTOS, ...mapa };
      fotos = { ...CACHE_FOTOS };
    }
    CACHE_NECESITA_PERMISO = avisoPermiso;
    necesitaPermiso = avisoPermiso;
  }

  async function refrescar(texto: string) {
    const id = ++turno;
    const enCache = CACHE_AUTORES.get(claveCache(texto));
    if (enCache) {
      autores = enCache;
      fotos = { ...CACHE_FOTOS };
      haCargado = true;
      cargando = false;
      void resolverRetratosEnLotes(enCache, id);
      return;
    } else if (!haCargado) {
      cargando = true;
    }
    error = false;
    try {
      const pagina = await cargar({ kind: 'author', search: texto, limit: 120 });
      if (id !== turno) return;
      if (CACHE_AUTORES.size >= 8) CACHE_AUTORES.delete(CACHE_AUTORES.keys().next().value ?? '');
      CACHE_AUTORES.set(claveCache(texto), pagina.shelves);
      autores = pagina.shelves;
      haCargado = true;
      cargando = false;
      void resolverRetratosEnLotes(pagina.shelves, id);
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

  function iniciales(nombre: string): string {
    const partes = nombre.trim().split(/\s+/).filter(Boolean);
    if (partes.length === 0) return '?';
    if (partes.length === 1) return (partes[0]?.slice(0, 2) ?? '?').toUpperCase();
    return `${partes[0]?.[0] ?? ''}${partes[partes.length - 1]?.[0] ?? ''}`.toUpperCase();
  }

  function tono(nombre: string): number {
    let hash = 0x811c9dc5;
    for (let i = 0; i < nombre.length; i += 1) {
      hash ^= nombre.charCodeAt(i);
      hash = Math.imul(hash, 0x01000193) >>> 0;
    }
    return hash % 3;
  }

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
        placeholder={t.buscarAutor ?? 'Filtrar autores'}
        aria-label={t.buscarAutor ?? 'Filtrar autores'}
        autocomplete="off"
        spellcheck="false"
        bind:value={busqueda}
      />
    </label>

    {#if necesitaPermiso}
      <div class="nb-aviso-red" role="status">
        <span>{t.fotosRedAviso ?? 'Activa los retratos en Ajustes.'}</span>
        {#if alActivarFotos}
          <Button variante="primario" deshabilitado={activando} onclick={activarFotos}>
            {t.activarFotos ?? 'Activar y buscar fotos'}
          </Button>
        {/if}
        {#if alAbrirAjustes}
          <Button variante="contorno" onclick={alAbrirAjustes}>
            {t.irAAjustes ?? 'Abrir Ajustes'}
          </Button>
        {/if}
      </div>
    {/if}
  </div>

  {#if error}
    <EmptyState icono="advertencia" mensaje={t.error ?? 'No se pudo leer'} />
  {:else if !haCargado && cargando}
    <div class="nb-subvista-estado" role="status">{t.cargando ?? 'Cargando'}…</div>
  {:else if autores.length === 0}
    <EmptyState
      icono="autor"
      mensaje={busquedaAplicada ? (t.sinResultados ?? 'Sin resultados') : (t.sinAutores ?? '')}
    />
  {:else}
    <ul class="nb-rejilla-autores">
      {#each autores as autor (autor.key)}
        {@const foto = fotos[autor.label]}
        {@const mostrarFoto = Boolean(foto?.hasPhoto && !rotos[foto.authorId])}
        {@const atribucion = foto?.license
          ? `${foto.attribution ? `${foto.attribution} · ` : ''}${foto.license}`
          : autor.label}
        <li>
          <button
            type="button"
            class="nb-tarjeta-autor"
            title={atribucion}
            onclick={() => alElegir(autor)}
          >
            <span class="nb-retrato" data-tono={tono(autor.label)}>
              {#if !mostrarFoto}
                <span class="nb-retrato-iniciales" aria-hidden="true">{iniciales(autor.label)}</span
                >
              {/if}
              {#if mostrarFoto && foto}
                <img
                  class="nb-retrato-img"
                  src={urlPortada('autor', foto.authorId, 200, revisiones[foto.authorId] ?? 0)}
                  alt=""
                  draggable="false"
                  decoding="sync"
                  width="200"
                  height="200"
                  onerror={() => {
                    rotos = { ...rotos, [foto.authorId]: true };
                  }}
                />
              {/if}
            </span>
            <span class="nb-autor-nombre">{autor.label}</span>
            <span class="nb-autor-obras">{etiquetaObras(autor.count)}</span>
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
    justify-content: space-between;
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

  .nb-aviso-red {
    display: inline-flex;
    align-items: center;
    gap: var(--nb-space-3);
    padding: var(--nb-space-2) var(--nb-space-3);
    border-radius: var(--nb-radius-md);
    border: 1px solid var(--m3c-outline-variant);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface-variant);
    font-size: var(--nb-text-sm);
  }

  .nb-subvista-estado {
    padding: var(--nb-space-6);
    color: var(--m3c-on-surface-variant);
    text-align: center;
  }

  .nb-rejilla-autores {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(9.5rem, 1fr));
    gap: var(--nb-space-4);
  }

  .nb-tarjeta-autor {
    width: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--nb-space-2);
    padding: var(--nb-space-3) var(--nb-space-2);
    border: 1px solid transparent;
    border-radius: var(--nb-radius-md);
    background: transparent;
    color: var(--m3c-on-surface);
    text-align: center;
    cursor: pointer;
    font: inherit;
    transition: background-color var(--nb-motion-fast) var(--nb-easing-estandar);
  }

  .nb-tarjeta-autor:hover {
    background: var(--m3c-surface-container-high);
  }

  .nb-tarjeta-autor:focus-visible {
    outline: 2px solid var(--m3c-primary);
    outline-offset: 2px;
  }

  .nb-retrato {
    position: relative;
    width: 6.5rem;
    height: 6.5rem;
    border-radius: var(--nb-radius-full);
    overflow: hidden;
    display: grid;
    place-items: center;
    background: var(--m3c-primary-container);
    color: var(--m3c-on-primary-container);
    border: 1px solid var(--m3c-outline-variant);
    flex-shrink: 0;
  }

  .nb-retrato[data-tono='1'] {
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
  }

  .nb-retrato[data-tono='2'] {
    background: var(--m3c-tertiary-container);
    color: var(--m3c-on-tertiary-container);
  }

  .nb-retrato-iniciales {
    font-family: var(--nb-font-ui);
    font-size: var(--nb-text-xl);
    font-weight: 700;
    letter-spacing: 0.02em;
  }

  .nb-retrato-img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .nb-autor-nombre {
    font-weight: 600;
    font-size: var(--nb-text-sm);
    line-height: 1.25;
    display: -webkit-box;
    line-clamp: 2;
    -webkit-line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }

  .nb-autor-obras {
    font-size: var(--nb-text-xs);
    color: var(--m3c-on-surface-variant);
  }
</style>
