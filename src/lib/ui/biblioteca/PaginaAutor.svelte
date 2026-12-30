<!--
  @component
  La página de un autor, como la de un artista en NB Sound: su retrato y sus
  cifras, y lo suyo por separado —series, colecciones y libros—. Antes elegir un
  autor solo filtraba la lista de libros; ahora se entra en él.

  Las series y colecciones abren la lista filtrada, y desde ella «Volver a
  Autores» trae de vuelta a esta página, que la carcasa recuerda.
-->
<script lang="ts">
  import { urlPortada } from '$core/ipc';
  import { versionDePortada } from '$core/portadas.svelte';
  import { idioma, textos } from '$lib/i18n';
  import { TEXTOS_DE_PANELES } from '$lib/i18n/locales/paneles';
  import type {
    AuthorOverview,
    AuthorPhoto,
    AuthorPhotosLookup,
    BrowseItem,
    BrowsePage,
    BrowseQuery,
    CollectionSummary,
    SeriesCover,
    Shelf
  } from '$lib/bindings';
  import { autoresBreves } from '$core/autores';

  import Icon from '../Icon.svelte';
  import Cover from '../vistas/Cover.svelte';
  import EmptyState from '../vistas/EmptyState.svelte';

  interface Props {
    /** El nombre del autor, que es la clave de su estantería. */
    nombre: string;
    cargarAutor: (nombre: string) => Promise<AuthorOverview>;
    cargarLibros: (query: BrowseQuery) => Promise<BrowsePage>;
    cargarPortadasSeries?: (keys: string[]) => Promise<SeriesCover[]>;
    buscarFotos?: (names: string[], language: string) => Promise<AuthorPhotosLookup>;
    recarga?: number;
    alVolver: () => void;
    alElegirSerie: (serie: Shelf) => void;
    alElegirColeccion: (coleccion: CollectionSummary) => void;
    /** Abre el libro, igual que pulsarlo en la rejilla de la biblioteca. */
    alAbrir?: (item: BrowseItem) => void;
    /** Abre la lista de libros con el filtro del autor, para ordenarla o paginarla. */
    alVerTodos: () => void;
    t: Readonly<Record<string, string>>;
  }

  let {
    nombre,
    cargarAutor,
    cargarLibros,
    cargarPortadasSeries,
    buscarFotos,
    recarga = 0,
    alVolver,
    alElegirSerie,
    alElegirColeccion,
    alAbrir,
    alVerTodos,
    t
  }: Props = $props();

  // Los textos propios de esta página viajan con ella, fuera del diccionario del arranque.
  const ta = $derived(TEXTOS_DE_PANELES[idioma()].autor);

  /** Cuántos libros se enseñan aquí; el resto, en la lista completa. */
  const LIBROS_EN_PAGINA = 60;

  const cifra = $derived(new Intl.NumberFormat(idioma()));
  let resumen = $state<AuthorOverview | null>(null);
  let libros = $state<BrowseItem[]>([]);
  let totalLibros = $state(0);
  let portadas = $state<Record<string, string>>({});
  let foto = $state<AuthorPhoto | null>(null);
  let fotoRota = $state(false);
  let fallo = $state(false);

  $effect(() => {
    const quien = nombre;
    void recarga;
    let vigente = true;
    fallo = false;
    void Promise.all([
      cargarAutor(quien),
      cargarLibros({
        sort: 'series',
        ascending: true,
        filter: { kind: 'author', value: quien },
        offset: 0,
        limit: LIBROS_EN_PAGINA
      })
    ])
      .then(async ([r, pagina]) => {
        if (!vigente) return;
        resumen = r;
        libros = pagina.items;
        totalLibros = pagina.total;
        const claves = r.series.map((s) => s.key);
        if (cargarPortadasSeries && claves.length > 0) {
          const mapa = await cargarPortadasSeries(claves).catch(() => []);
          if (vigente) portadas = Object.fromEntries(mapa.map((p) => [p.series, p.editionId]));
        } else {
          portadas = {};
        }
      })
      .catch(() => {
        if (vigente) fallo = true;
      });
    // El retrato es un adorno: si no llega, quedan las iniciales.
    fotoRota = false;
    void buscarFotos?.([quien], idioma())
      .then((r) => {
        if (vigente) foto = r.photos.find((p) => p.name === quien) ?? null;
      })
      .catch(() => undefined);
    return () => {
      vigente = false;
    };
  });

  function iniciales(texto: string): string {
    const partes = texto.trim().split(/\s+/).filter(Boolean);
    if (partes.length === 0) return '?';
    if (partes.length === 1) return (partes[0]?.slice(0, 2) ?? '?').toUpperCase();
    return `${partes[0]?.[0] ?? ''}${partes[partes.length - 1]?.[0] ?? ''}`.toUpperCase();
  }

  function tono(texto: string): number {
    let hash = 0x811c9dc5;
    for (let i = 0; i < texto.length; i += 1) {
      hash ^= texto.charCodeAt(i);
      hash = Math.imul(hash, 0x01000193) >>> 0;
    }
    return hash % 3;
  }

  const obras = (n: number) =>
    n === 1 ? t.unaObra : (t.variasObras ?? '{n}').replace('{n}', cifra.format(n));
  const suyos = (n: number) =>
    n === 1 ? ta.autorUnoSuyo : (ta.autorVariosSuyos ?? '{n}').replace('{n}', cifra.format(n));
  const mostrarFoto = $derived(Boolean(foto?.hasPhoto && !fotoRota));
</script>

<div class="nb-autor">
  <button type="button" class="nb-autor-volver" onclick={alVolver}>
    <Icon nombre="atras" tamano={15} />
    {(t.volverA ?? '{lugar}').replace('{lugar}', t.pestanaAutores ?? '')}
  </button>

  <header class="nb-autor-cabecera">
    <span class="nb-autor-retrato" data-tono={tono(nombre)}>
      {#if mostrarFoto && foto}
        <img
          src={urlPortada('autor', foto.authorId, 400)}
          alt=""
          draggable="false"
          width="400"
          height="400"
          onerror={() => (fotoRota = true)}
        />
      {:else}
        <span class="nb-autor-iniciales" aria-hidden="true">{iniciales(nombre)}</span>
      {/if}
    </span>
    <div class="nb-autor-datos">
      <span class="nb-autor-rotulo">{ta.autorRotulo}</span>
      <h2 class="nb-autor-nombre">{nombre}</h2>
      {#if resumen}
        <dl class="nb-autor-cifras">
          <div>
            <dt>{t.pestanaLibros}</dt>
            <dd>{cifra.format(resumen.books)}</dd>
          </div>
          <div>
            <dt>{t.pestanaSeries}</dt>
            <dd>{cifra.format(resumen.series.length)}</dd>
          </div>
          <div>
            <dt>{ta.autorLeyendo}</dt>
            <dd>{cifra.format(resumen.started)}</dd>
          </div>
          <div>
            <dt>{ta.autorTerminados}</dt>
            <dd>{cifra.format(resumen.finished)}</dd>
          </div>
        </dl>
        {#if resumen.books > 0}
          <div
            class="nb-autor-avance"
            role="img"
            aria-label={(ta.autorAvance ?? '')
              .replace('{leidos}', cifra.format(resumen.finished))
              .replace('{total}', cifra.format(resumen.books))}
          >
            <span
              class="nb-autor-avance-hecho"
              style:width="{(resumen.finished / resumen.books) * 100}%"
            ></span>
            <span
              class="nb-autor-avance-curso"
              style:width="{(resumen.started / resumen.books) * 100}%"
            ></span>
          </div>
        {/if}
      {/if}
    </div>
  </header>

  {#if fallo}
    <EmptyState icono="advertencia" mensaje={t.error ?? ''} />
  {:else if resumen}
    {#if resumen.series.length > 0}
      <section class="nb-autor-seccion" aria-labelledby="autor-series">
        <h3 id="autor-series">{t.pestanaSeries}</h3>
        <ul class="nb-autor-rejilla">
          {#each resumen.series as serie (serie.key)}
            {@const edicion = portadas[serie.key]}
            <li>
              <button type="button" class="nb-autor-tarjeta" onclick={() => alElegirSerie(serie)}>
                <Cover
                  titulo={serie.label}
                  autor={nombre}
                  imagen={edicion
                    ? urlPortada('libro', edicion, 400, versionDePortada(edicion))
                    : null}
                  fluida
                />
                <span class="nb-autor-tarjeta-titulo" title={serie.label}>{serie.label}</span>
                <span class="nb-autor-tarjeta-sub">{obras(serie.count)}</span>
              </button>
            </li>
          {/each}
        </ul>
      </section>
    {/if}

    {#if resumen.collections.length > 0}
      <section class="nb-autor-seccion" aria-labelledby="autor-colecciones">
        <h3 id="autor-colecciones">{t.pestanaColecciones}</h3>
        <ul class="nb-autor-colecciones">
          {#each resumen.collections as coleccion (coleccion.id)}
            <li>
              <button
                type="button"
                class="nb-autor-coleccion"
                onclick={() => alElegirColeccion(coleccion)}
              >
                <span class="nb-autor-coleccion-icono" aria-hidden="true">
                  <Icon nombre={coleccion.kind === 'rule' ? 'filtrar' : 'carpeta'} tamano={18} />
                </span>
                <span class="nb-autor-coleccion-texto">
                  <span class="nb-autor-tarjeta-titulo">{coleccion.name}</span>
                  <span class="nb-autor-tarjeta-sub">{suyos(coleccion.members)}</span>
                </span>
                <Icon nombre="derecha" tamano={16} />
              </button>
            </li>
          {/each}
        </ul>
      </section>
    {/if}

    <section class="nb-autor-seccion" aria-labelledby="autor-libros">
      <div class="nb-autor-seccion-cabecera">
        <h3 id="autor-libros">{t.pestanaLibros}</h3>
        {#if totalLibros > 0}
          <button type="button" class="nb-autor-ver-todo" onclick={alVerTodos}>
            {ta.autorVerLista}
            <Icon nombre="derecha" tamano={14} />
          </button>
        {/if}
      </div>
      {#if libros.length === 0}
        <EmptyState icono="biblioteca" mensaje={t.vacio ?? ''} />
      {:else}
        <ul class="nb-autor-rejilla">
          {#each libros as item (item.editionId)}
            <li>
              <button
                type="button"
                class="nb-autor-tarjeta"
                disabled={!item.fileId}
                onclick={() => alAbrir?.(item)}
              >
                <Cover
                  titulo={item.title}
                  autor={autoresBreves(item.authors, textos().ficha.autoresMas)}
                  imagen={item.coverPath
                    ? urlPortada('libro', item.editionId, 400, versionDePortada(item.editionId))
                    : null}
                  fluida
                  progreso={item.progression}
                />
                <span class="nb-autor-tarjeta-titulo" title={item.title}>{item.title}</span>
                {#if item.seriesTitle}
                  <span class="nb-autor-tarjeta-sub">
                    {item.seriesTitle}{item.seriesIndex !== null
                      ? ` · ${cifra.format(item.seriesIndex)}`
                      : ''}
                  </span>
                {/if}
              </button>
            </li>
          {/each}
        </ul>
        {#if totalLibros > libros.length}
          <p class="nb-autor-mas">
            {(ta.autorMasLibros ?? '')
              .replace('{n}', cifra.format(libros.length))
              .replace('{total}', cifra.format(totalLibros))}
          </p>
        {/if}
      {/if}
    </section>
  {:else}
    <div class="nb-autor-cargando" role="status">{t.cargando}…</div>
  {/if}
</div>

<style>
  .nb-autor {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-6);
    min-width: 0;
  }

  .nb-autor-volver {
    align-self: flex-start;
    display: inline-flex;
    align-items: center;
    gap: var(--nb-space-2);
    height: 2rem;
    padding: 0 var(--nb-space-3);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--nb-radius-full);
    background: transparent;
    color: var(--m3c-on-surface-variant);
    font: inherit;
    font-size: var(--nb-text-sm);
    cursor: pointer;
    transition: background var(--nb-motion-fast) var(--nb-easing);
  }

  .nb-autor-volver:hover {
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface);
  }

  .nb-autor-volver:focus-visible,
  .nb-autor-tarjeta:focus-visible,
  .nb-autor-coleccion:focus-visible,
  .nb-autor-ver-todo:focus-visible {
    outline: 2px solid var(--m3c-primary);
    outline-offset: 2px;
  }

  .nb-autor-cabecera {
    display: flex;
    align-items: center;
    gap: var(--nb-space-6);
    padding: var(--nb-space-6);
    border: var(--nb-borde-tarjeta);
    border-radius: var(--nb-radio-hero);
    /* El mismo tono que la marquesina de Inicio: la cabecera es la pieza grande. */
    background: linear-gradient(135deg, var(--nb-velo), var(--m3c-surface-container));
    box-shadow: var(--nb-sombra-tarjeta);
  }

  .nb-autor-retrato {
    position: relative;
    flex: 0 0 auto;
    width: 9rem;
    height: 9rem;
    border-radius: var(--nb-radius-full);
    overflow: hidden;
    display: grid;
    place-items: center;
    background: var(--m3c-primary-container);
    color: var(--m3c-on-primary-container);
    border: 1px solid var(--m3c-outline-variant);
  }

  .nb-autor-retrato[data-tono='1'] {
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
  }

  .nb-autor-retrato[data-tono='2'] {
    background: var(--m3c-tertiary-container);
    color: var(--m3c-on-tertiary-container);
  }

  .nb-autor-retrato img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .nb-autor-iniciales {
    font-size: var(--nb-text-2xl);
    font-weight: 700;
    letter-spacing: 0.02em;
  }

  .nb-autor-datos {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-2);
    min-width: 0;
    flex: 1 1 auto;
  }

  .nb-autor-rotulo {
    font-size: var(--nb-text-xs);
    font-weight: 600;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--m3c-primary);
  }

  .nb-autor-nombre {
    margin: 0;
    font-size: var(--nb-text-2xl);
    font-weight: 700;
    line-height: 1.15;
    color: var(--m3c-on-surface);
    overflow-wrap: anywhere;
  }

  .nb-autor-cifras {
    display: flex;
    flex-wrap: wrap;
    gap: var(--nb-space-6);
    margin: var(--nb-space-2) 0 0;
  }

  .nb-autor-cifras div {
    display: flex;
    flex-direction: column-reverse;
    gap: 2px;
  }

  .nb-autor-cifras dt {
    font-size: var(--nb-text-xs);
    color: var(--m3c-on-surface-variant);
  }

  .nb-autor-cifras dd {
    margin: 0;
    font-size: var(--nb-text-xl);
    font-weight: 700;
    font-variant-numeric: tabular-nums;
    color: var(--m3c-on-surface);
  }

  /* Terminados y en curso, uno tras otro, sobre el total de sus libros. */
  .nb-autor-avance {
    display: flex;
    width: 100%;
    max-width: 24rem;
    height: 6px;
    margin-top: var(--nb-space-2);
    border-radius: var(--nb-radius-full);
    background: var(--m3c-surface-container-highest);
    overflow: hidden;
  }

  .nb-autor-avance-hecho {
    background: var(--m3c-primary);
  }

  .nb-autor-avance-curso {
    background: var(--m3c-tertiary);
  }

  .nb-autor-seccion {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-3);
  }

  .nb-autor-seccion h3 {
    margin: 0;
    font-size: var(--nb-text-lg);
    font-weight: 600;
    color: var(--m3c-on-surface);
  }

  .nb-autor-seccion-cabecera {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--nb-space-3);
  }

  .nb-autor-ver-todo {
    display: inline-flex;
    align-items: center;
    gap: var(--nb-space-1);
    padding: var(--nb-space-1) var(--nb-space-2);
    border: none;
    border-radius: var(--nb-radius-sm);
    background: transparent;
    color: var(--m3c-primary);
    font: inherit;
    font-size: var(--nb-text-sm);
    font-weight: 600;
    cursor: pointer;
  }

  .nb-autor-ver-todo:hover {
    background: var(--m3c-surface-container-high);
  }

  .nb-autor-rejilla {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(9.25rem, 1fr));
    gap: var(--nb-space-4);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .nb-autor-tarjeta {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-1);
    width: 100%;
    padding: var(--nb-space-2);
    border: none;
    border-radius: var(--nb-radius-md);
    background: transparent;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
    transition: background var(--nb-motion-fast) var(--nb-easing);
  }

  .nb-autor-tarjeta:hover:not(:disabled) {
    background: var(--m3c-surface-container-high);
  }

  .nb-autor-tarjeta:disabled {
    opacity: 0.55;
    cursor: not-allowed;
  }

  .nb-autor-tarjeta-titulo {
    margin-top: var(--nb-space-1);
    font-size: var(--nb-text-sm);
    font-weight: 600;
    color: var(--m3c-on-surface);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .nb-autor-tarjeta-sub {
    font-size: var(--nb-text-xs);
    color: var(--m3c-on-surface-variant);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .nb-autor-colecciones {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(15rem, 1fr));
    gap: var(--nb-space-3);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .nb-autor-coleccion {
    display: flex;
    align-items: center;
    gap: var(--nb-space-3);
    width: 100%;
    padding: var(--nb-space-3);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--nb-radius-md);
    background: var(--m3c-surface-container-low);
    color: var(--m3c-on-surface-variant);
    font: inherit;
    text-align: left;
    cursor: pointer;
    transition: background var(--nb-motion-fast) var(--nb-easing);
  }

  .nb-autor-coleccion:hover {
    background: var(--m3c-surface-container-high);
  }

  .nb-autor-coleccion-icono {
    display: grid;
    place-items: center;
    flex: 0 0 auto;
    width: 2.5rem;
    height: 2.5rem;
    border-radius: var(--nb-radius-md);
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
  }

  .nb-autor-coleccion-texto {
    display: flex;
    flex-direction: column;
    min-width: 0;
    flex: 1 1 auto;
  }

  .nb-autor-mas,
  .nb-autor-cargando {
    margin: 0;
    font-size: var(--nb-text-sm);
    color: var(--m3c-on-surface-variant);
  }

  :global([data-ancho='compacto']) .nb-autor-cabecera {
    flex-direction: column;
    align-items: flex-start;
  }
</style>
