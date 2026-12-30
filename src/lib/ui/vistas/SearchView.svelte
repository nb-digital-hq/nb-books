<!--
  @component
  Buscador a vista completa (estilo NB Sound): al enfocar o escribir en la caja global
  de la barra superior, presenta autores con retrato, series, colecciones, títulos y
  coincidencias dentro de los libros sin encajonar los resultados en un desplegable.
-->
<script lang="ts" module>
  import type { AuthorPhoto, Shelf } from '$lib/bindings';

  const CACHE_AUTORES_BUSCAR = new Map<string, Shelf[]>();
  const CACHE_SERIES_BUSCAR = new Map<string, Shelf[]>();
  let CACHE_FOTOS_BUSCAR: Record<string, AuthorPhoto> = {};
  let CACHE_PORTADAS_BUSCAR: Record<string, string> = {};
</script>

<script lang="ts">
  import { untrack } from 'svelte';
  import { authorPhotosLookup, librarySeriesCovers, libraryShelves, urlPortada } from '$core/ipc';
  import { versionDePortada } from '$core/portadas.svelte';
  import { idioma, textos } from '$lib/i18n';
  import type {
    CollectionSummary,
    Locator,
    NavigationEntry,
    Results,
    Scope,
    SearchStatus,
    SemanticHit,
    SeriesCover
  } from '$lib/bindings';

  import Button from '../Button.svelte';
  import Icon from '../Icon.svelte';
  import Cover from './Cover.svelte';
  import SearchPanel from './SearchPanel.svelte';

  interface Props {
    consulta?: string;
    alBuscar: (consulta: string, alcance: Scope) => Promise<Results>;
    alBuscarPorSignificado?: (consulta: string, alcance: Scope) => Promise<SemanticHit[]>;
    documentoAbierto?: {
      editionId: string;
      titulo: string;
      navegacion?: readonly NavigationEntry[];
    } | null;
    estadoDeBusqueda?: SearchStatus | null;
    colecciones?: readonly CollectionSummary[];
    alAbrirEdicion?: (fileId: string | null) => void;
    alSaltar?: (fileId: string | null, locator: Locator) => void;
    alElegirAutor?: (autor: Shelf) => void;
    alElegirSerie?: (serie: Shelf) => void;
    alElegirColeccion?: (col: CollectionSummary) => void;
    alCerrar?: () => void;
  }

  let {
    consulta = $bindable(''),
    alBuscar,
    alBuscarPorSignificado,
    documentoAbierto = null,
    estadoDeBusqueda = null,
    colecciones = [],
    alAbrirEdicion,
    alSaltar,
    alElegirAutor,
    alElegirSerie,
    alElegirColeccion,
    alCerrar
  }: Props = $props();

  const t = $derived(textos().buscar);
  const tb = $derived(textos().biblioteca);
  const cifra = $derived(new Intl.NumberFormat(idioma()));
  const limpia = $derived(consulta.trim());

  let autores = $state<Shelf[]>(CACHE_AUTORES_BUSCAR.get(untrack(() => consulta.trim())) ?? []);
  let series = $state<Shelf[]>(CACHE_SERIES_BUSCAR.get(untrack(() => consulta.trim())) ?? []);
  let portadasSeries = $state<Record<string, string>>({ ...CACHE_PORTADAS_BUSCAR });
  let fotosAutores = $state<Record<string, AuthorPhoto>>({ ...CACHE_FOTOS_BUSCAR });
  let fotosRotas = $state<Record<string, boolean>>({});
  let turno = 0;

  const coleccionesCoincidentes = $derived.by(() => {
    if (!limpia) return [];
    const q = limpia.toLocaleLowerCase(idioma());
    return colecciones.filter((c) => c.name.toLocaleLowerCase(idioma()).includes(q)).slice(0, 8);
  });

  $effect(() => {
    const q = limpia;
    if (q.length < 2) {
      autores = [];
      series = [];
      return;
    }
    const ca = CACHE_AUTORES_BUSCAR.get(q);
    const cs = CACHE_SERIES_BUSCAR.get(q);
    if (ca) autores = ca;
    if (cs) series = cs;

    const id = ++turno;
    const temporizador = setTimeout(() => {
      void Promise.all([
        libraryShelves({ kind: 'author', search: q, limit: 8 }),
        libraryShelves({ kind: 'series', search: q, limit: 8 })
      ])
        .then(async ([resAutores, resSeries]) => {
          if (id !== turno) return;
          const clavesSeries = resSeries.shelves.map((s) => s.key);
          const nombresAutores = resAutores.shelves.map((a) => a.label);

          const [portadas, retratos] = await Promise.all([
            clavesSeries.length > 0 ? librarySeriesCovers(clavesSeries).catch(() => []) : [],
            nombresAutores.length > 0
              ? authorPhotosLookup(nombresAutores, idioma()).catch(() => null)
              : null
          ]);
          if (id !== turno) return;

          const mapaSeries: Record<string, string> = {};
          for (const p of portadas as SeriesCover[]) {
            mapaSeries[p.series] = p.editionId;
          }
          CACHE_PORTADAS_BUSCAR = { ...CACHE_PORTADAS_BUSCAR, ...mapaSeries };
          portadasSeries = { ...CACHE_PORTADAS_BUSCAR };

          if (retratos) {
            const mapaAutores: Record<string, AuthorPhoto> = {};
            for (const f of retratos.photos) mapaAutores[f.name] = f;
            CACHE_FOTOS_BUSCAR = { ...CACHE_FOTOS_BUSCAR, ...mapaAutores };
            fotosAutores = { ...CACHE_FOTOS_BUSCAR };
          }

          CACHE_AUTORES_BUSCAR.set(q, resAutores.shelves);
          CACHE_SERIES_BUSCAR.set(q, resSeries.shelves);
          autores = resAutores.shelves;
          series = resSeries.shelves;
        })
        .catch(() => {
          if (id !== turno) return;
          autores = [];
          series = [];
        });
    }, 180);

    return () => clearTimeout(temporizador);
  });

  function iniciales(nombre: string): string {
    const partes = nombre.trim().split(/\s+/).filter(Boolean);
    if (partes.length === 0) return '?';
    if (partes.length === 1) return (partes[0]?.slice(0, 2) ?? '?').toUpperCase();
    return `${partes[0]?.[0] ?? ''}${partes[partes.length - 1]?.[0] ?? ''}`.toUpperCase();
  }

  function etiquetaObras(n: number): string {
    return n === 1 ? tb.unaObra : tb.variasObras.replace('{n}', cifra.format(n));
  }
</script>

<section class="nb-vista-buscar" aria-label={t.region}>
  <header class="nb-buscar-cabecera">
    <div class="nb-buscar-titular">
      <h2>{t.region}</h2>
      {#if limpia}
        <span class="nb-buscar-termino">{idioma() === 'en' ? `“${limpia}”` : `«${limpia}»`}</span>
      {/if}
    </div>
    {#if alCerrar}
      <Button variante="secundario" onclick={alCerrar}>
        <Icon nombre="cerrar" tamano={16} />
        {t.cerrar}
      </Button>
    {/if}
  </header>

  <div class="nb-buscar-contenido">
    {#if !limpia}
      <div class="nb-buscar-bienvenida">
        <div class="nb-bienvenida-icono">
          <Icon nombre="buscar" tamano={34} />
        </div>
        <p class="nb-bienvenida-texto">{t.bienvenida}</p>
        <div class="nb-bienvenida-etiquetas">
          <span>{t.autores}</span>
          <span>{t.series}</span>
          <span>{t.colecciones}</span>
          <span>{t.libros}</span>
          <span>{t.corpus}</span>
        </div>
      </div>
    {:else}
      {#if autores.length > 0}
        <section class="nb-bloque-entidad" aria-label={t.autores}>
          <h3 class="nb-bloque-titulo">{t.autores}</h3>
          <ul class="nb-tira-autores">
            {#each autores as autor (autor.key)}
              {@const foto = fotosAutores[autor.label]}
              {@const tieneFoto = Boolean(foto?.hasPhoto && !fotosRotas[foto.authorId])}
              <li>
                <button type="button" class="nb-ficha-autor" onclick={() => alElegirAutor?.(autor)}>
                  <span class="nb-avatar">
                    <span class="nb-avatar-iniciales" aria-hidden="true"
                      >{iniciales(autor.label)}</span
                    >
                    {#if tieneFoto && foto}
                      <img
                        src={urlPortada('autor', foto.authorId, 200)}
                        alt=""
                        draggable="false"
                        decoding="async"
                        onerror={() => {
                          fotosRotas = { ...fotosRotas, [foto.authorId]: true };
                        }}
                      />
                    {/if}
                  </span>
                  <span class="nb-entidad-meta">
                    <span class="nb-entidad-nombre">{autor.label}</span>
                    <span class="nb-entidad-cuenta">{etiquetaObras(autor.count)}</span>
                  </span>
                </button>
              </li>
            {/each}
          </ul>
        </section>
      {/if}

      {#if series.length > 0}
        <section class="nb-bloque-entidad" aria-label={t.series}>
          <h3 class="nb-bloque-titulo">{t.series}</h3>
          <ul class="nb-tira-series">
            {#each series as serie (serie.key)}
              {@const edId = portadasSeries[serie.key]}
              <li>
                <button type="button" class="nb-ficha-serie" onclick={() => alElegirSerie?.(serie)}>
                  <Cover
                    titulo={serie.label}
                    autor={etiquetaObras(serie.count)}
                    imagen={edId ? urlPortada('libro', edId, 200, versionDePortada(edId)) : null}
                    ancho={52}
                  />
                  <span class="nb-entidad-meta">
                    <span class="nb-entidad-nombre">{serie.label}</span>
                    <span class="nb-entidad-cuenta">{etiquetaObras(serie.count)}</span>
                  </span>
                </button>
              </li>
            {/each}
          </ul>
        </section>
      {/if}

      {#if coleccionesCoincidentes.length > 0}
        <section class="nb-bloque-entidad" aria-label={t.colecciones}>
          <h3 class="nb-bloque-titulo">{t.colecciones}</h3>
          <div class="nb-tira-colecciones">
            {#each coleccionesCoincidentes as col (col.id)}
              <button
                type="button"
                class="nb-ficha-coleccion"
                onclick={() => alElegirColeccion?.(col)}
              >
                <Icon nombre="carpeta" tamano={18} />
                <span>{col.name}</span>
                <span class="nb-entidad-cuenta">({cifra.format(col.members)})</span>
              </button>
            {/each}
          </div>
        </section>
      {/if}
    {/if}

    <section class="nb-bloque-libros" aria-label={t.libros}>
      <SearchPanel
        conCaja={false}
        bind:consulta
        {alBuscar}
        {alBuscarPorSignificado}
        {documentoAbierto}
        {estadoDeBusqueda}
        {alAbrirEdicion}
        {alSaltar}
      />
    </section>
  </div>
</section>

<style>
  .nb-vista-buscar {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-5);
    padding: var(--nb-space-5) var(--nb-space-6);
    min-height: 100%;
    max-width: 72rem;
    margin-inline: auto;
  }

  .nb-buscar-cabecera {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--nb-space-3);
    flex-wrap: wrap;
  }

  .nb-buscar-titular {
    display: flex;
    align-items: baseline;
    gap: var(--nb-space-3);
    min-width: 0;
  }

  .nb-buscar-titular h2 {
    margin: 0;
    font-family: var(--nb-font-ui);
    font-size: var(--nb-text-xl);
    font-weight: 700;
    letter-spacing: -0.02em;
  }

  .nb-buscar-termino {
    color: var(--m3c-on-surface-variant);
    font-size: var(--nb-text-md);
  }

  .nb-buscar-bienvenida {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--nb-space-3);
    padding: var(--nb-space-4) var(--nb-space-4) var(--nb-space-2);
    text-align: center;
  }

  .nb-bienvenida-icono {
    width: 4.5rem;
    height: 4.5rem;
    border-radius: var(--nb-radius-full);
    display: grid;
    place-items: center;
    background: var(--m3c-surface-container-high);
    color: var(--m3c-primary);
  }

  .nb-bienvenida-texto {
    margin: 0;
    max-width: 34rem;
    color: var(--m3c-on-surface-variant);
    font-size: var(--nb-text-md);
    line-height: 1.5;
  }

  .nb-bienvenida-etiquetas {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: var(--nb-space-2);
  }

  .nb-bienvenida-etiquetas span {
    padding: var(--nb-space-1) var(--nb-space-3);
    border-radius: var(--nb-radius-full);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface-variant);
    font-size: var(--nb-text-xs);
  }

  .nb-buscar-contenido {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-5);
  }

  .nb-bloque-entidad {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-3);
  }

  .nb-bloque-titulo {
    margin: 0;
    font-size: var(--nb-text-xs);
    font-weight: 700;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--m3c-on-surface-variant);
  }

  .nb-tira-autores,
  .nb-tira-series {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(15rem, 1fr));
    gap: var(--nb-space-3);
  }

  .nb-ficha-autor,
  .nb-ficha-serie {
    width: 100%;
    display: flex;
    align-items: center;
    gap: var(--nb-space-3);
    padding: var(--nb-space-2) var(--nb-space-3);
    border: var(--nb-borde-tarjeta);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container-high);
    box-shadow: var(--nb-sombra-tarjeta);
    color: var(--m3c-on-surface);
    font: inherit;
    text-align: left;
    cursor: pointer;
    transition: background-color var(--nb-motion-fast) var(--nb-easing-estandar);
  }

  .nb-ficha-autor:hover,
  .nb-ficha-serie:hover {
    background: var(--m3c-surface-container-highest);
  }

  .nb-avatar {
    position: relative;
    width: 3.25rem;
    height: 3.25rem;
    border-radius: var(--nb-radius-full);
    overflow: hidden;
    display: grid;
    place-items: center;
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
    flex-shrink: 0;
  }

  .nb-avatar-iniciales {
    font-weight: 700;
    font-size: var(--nb-text-sm);
  }

  .nb-avatar img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .nb-entidad-meta {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .nb-entidad-nombre {
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .nb-entidad-cuenta {
    font-size: var(--nb-text-xs);
    color: var(--m3c-on-surface-variant);
  }

  .nb-tira-colecciones {
    display: flex;
    flex-wrap: wrap;
    gap: var(--nb-space-2);
  }

  .nb-ficha-coleccion {
    display: inline-flex;
    align-items: center;
    gap: var(--nb-space-2);
    padding: var(--nb-space-2) var(--nb-space-3);
    border: var(--nb-borde-tarjeta);
    border-radius: var(--nb-radio-control);
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--nb-text-sm);
    cursor: pointer;
  }

  .nb-ficha-coleccion:hover {
    background: var(--m3c-surface-container-highest);
  }

  .nb-bloque-libros {
    display: flex;
    flex-direction: column;
  }
</style>
