<!--
  @component
  «+ Añadir obras» a una colección desde la pestaña Colecciones: busca en la
  biblioteca y marca varias obras de una vez, sin abrir la ficha libro a libro.
  Las que ya están en la colección salen marcadas y no se pueden desmarcar aquí.
-->
<script lang="ts">
  import type { BrowseItem, BrowsePage, BrowseQuery, CollectionSummary } from '$lib/bindings';
  import { autoresBreves } from '$core/autores';
  import Button from '../Button.svelte';
  import Dialogo from '../Dialogo.svelte';
  import Icon from '../Icon.svelte';

  interface Props {
    abierto: boolean;
    cerrar: () => void;
    coleccion: CollectionSummary | null;
    cargar: (query: BrowseQuery) => Promise<BrowsePage>;
    alAnadir: (coleccion: string, ediciones: string[]) => Promise<void>;
    texto: (clave: string) => string;
  }

  let { abierto, cerrar, coleccion, cargar, alAnadir, texto }: Props = $props();

  let obras = $state<BrowseItem[]>([]);
  let yaDentro = $state<Set<string>>(new Set());
  let marcadas = $state<Set<string>>(new Set());
  let filtro = $state('');
  let cargando = $state(false);
  let ocupado = $state(false);

  const LIMITE = 2000;
  const normal = (s: string) =>
    s
      .normalize('NFD')
      .replace(/\p{Diacritic}/gu, '')
      .toLowerCase();

  $effect(() => {
    if (!abierto || !coleccion) return;
    const id = coleccion.id;
    filtro = '';
    marcadas = new Set();
    cargando = true;
    const base = { sort: 'title', ascending: true, offset: 0, limit: LIMITE } as const;
    Promise.all([
      cargar({ ...base, filter: { kind: 'all' } }),
      cargar({ ...base, filter: { kind: 'collection', value: id } })
    ])
      .then(([todas, dentro]) => {
        obras = todas.items;
        yaDentro = new Set(dentro.items.map((o) => o.editionId));
      })
      .catch(() => (obras = []))
      .finally(() => (cargando = false));
  });

  const visibles = $derived.by(() => {
    const q = normal(filtro.trim());
    if (!q) return obras;
    return obras.filter((o) => normal(`${o.title} ${o.authors ?? ''}`).includes(q));
  });

  function alternar(id: string) {
    if (yaDentro.has(id)) return;
    const s = new Set(marcadas);
    if (s.has(id)) s.delete(id);
    else s.add(id);
    marcadas = s;
  }

  async function anadir() {
    if (!coleccion || marcadas.size === 0 || ocupado) return;
    ocupado = true;
    try {
      await alAnadir(coleccion.id, [...marcadas]);
      cerrar();
    } finally {
      ocupado = false;
    }
  }
</script>

<Dialogo
  titulo={texto('anadirObrasA').replace('{nombre}', coleccion?.name ?? '')}
  {abierto}
  {cerrar}
  etiquetaCerrar={texto('cerrar')}
>
  <div class="nb-ao">
    <label class="nb-ao-buscar">
      <Icon nombre="buscar" tamano={16} />
      <input
        type="search"
        placeholder={texto('filtrarObras')}
        aria-label={texto('filtrarObras')}
        autocomplete="off"
        bind:value={filtro}
      />
    </label>

    {#if cargando}
      <p class="nb-ao-estado" role="status">{texto('cargando')}…</p>
    {:else if visibles.length === 0}
      <p class="nb-ao-estado">{texto('sinResultados')}</p>
    {:else}
      <ul class="nb-ao-lista">
        {#each visibles.slice(0, 300) as obra (obra.editionId)}
          {@const dentro = yaDentro.has(obra.editionId)}
          <li>
            <label class="nb-ao-fila" data-dentro={dentro || undefined}>
              <input
                type="checkbox"
                checked={dentro || marcadas.has(obra.editionId)}
                disabled={dentro}
                onchange={() => alternar(obra.editionId)}
              />
              <span class="nb-ao-texto">
                <span class="nb-ao-titulo">{obra.title}</span>
                <span class="nb-ao-autor">{autoresBreves(obra.authors, texto('autoresMas'))}</span>
              </span>
            </label>
          </li>
        {/each}
      </ul>
    {/if}

    <div class="nb-ao-acciones">
      <span class="nb-ao-cuenta"
        >{texto('seleccionados').replace('{n}', String(marcadas.size))}</span
      >
      <Button variante="contorno" onclick={cerrar}>{texto('cancelar')}</Button>
      <Button
        variante="primario"
        deshabilitado={marcadas.size === 0 || ocupado}
        onclick={() => void anadir()}
      >
        <Icon nombre="mas" tamano={15} />
        {texto('anadirObras')}
      </Button>
    </div>
  </div>
</Dialogo>

<style>
  .nb-ao {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-3);
  }

  .nb-ao-buscar {
    display: flex;
    align-items: center;
    gap: var(--nb-space-2);
    min-height: 2.375rem;
    padding: 0 var(--nb-space-3);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--nb-radio-control);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface-variant);
  }

  .nb-ao-buscar input {
    flex: 1;
    min-width: 0;
    border: none;
    background: transparent;
    color: var(--m3c-on-surface);
    font: inherit;
  }

  .nb-ao-lista {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-1);
    max-height: 22rem;
    margin: 0;
    padding: 0;
    overflow-y: auto;
    list-style: none;
  }

  .nb-ao-fila {
    display: flex;
    align-items: center;
    gap: var(--nb-space-3);
    padding: var(--nb-space-2) var(--nb-space-3);
    border-radius: var(--nb-radius-md);
    background: var(--m3c-surface-container);
    cursor: pointer;
  }

  .nb-ao-fila:hover {
    background: var(--m3c-surface-container-highest);
  }

  .nb-ao-fila[data-dentro] {
    opacity: 0.6;
    cursor: default;
  }

  .nb-ao-fila input {
    width: 1.125rem;
    height: 1.125rem;
    accent-color: var(--m3c-primary);
  }

  .nb-ao-texto {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .nb-ao-titulo,
  .nb-ao-autor {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .nb-ao-autor {
    color: var(--m3c-on-surface-variant);
    font-size: var(--nb-text-xs);
  }

  .nb-ao-estado {
    margin: 0;
    color: var(--m3c-on-surface-variant);
  }

  .nb-ao-acciones {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: var(--nb-space-2);
  }

  .nb-ao-cuenta {
    margin-inline-end: auto;
    color: var(--m3c-on-surface-variant);
    font-size: var(--nb-text-sm);
  }
</style>
