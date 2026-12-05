<!--
  @component
  Elegir colecciones para una o varias obras, desde la Biblioteca (lote, tarjeta o
  fila). Con una sola obra enseña sus pertenencias y permite quitar; con varias,
  solo añade. Se puede crear una colección nueva sin salir del diálogo.

  No escribe nada por sí mismo: devuelve lo que hay que añadir y quitar, y quien lo
  abre lo manda al runtime. El runtime anuncia el cambio por el bus, y con él se
  releen la ficha (`DetailPanel`), los recuentos y la biblioteca.
-->
<script lang="ts">
  import type { CollectionSummary } from '$lib/bindings';
  import Button from '../Button.svelte';
  import Dialogo from '../Dialogo.svelte';
  import Icon from '../Icon.svelte';

  interface Props {
    abierto: boolean;
    cerrar: () => void;
    colecciones: readonly CollectionSummary[];
    /** Las obras afectadas. */
    ediciones: readonly string[];
    /** Pertenencias actuales de una sola obra; sin ella, el diálogo solo añade. */
    pertenencia?: (edicion: string) => Promise<string[]>;
    alCrear: (nombre: string) => Promise<CollectionSummary | null>;
    alAplicar: (anadir: string[], quitar: string[]) => Promise<void>;
    texto: (clave: string) => string;
  }

  let { abierto, cerrar, colecciones, ediciones, pertenencia, alCrear, alAplicar, texto }: Props =
    $props();

  let inicial = $state<Set<string>>(new Set());
  let marcadas = $state<Set<string>>(new Set());
  let nombreNueva = $state('');
  let ocupado = $state(false);

  const unaSola = $derived(ediciones.length === 1 && Boolean(pertenencia));

  $effect(() => {
    if (!abierto) return;
    nombreNueva = '';
    inicial = new Set();
    marcadas = new Set();
    const edicion = ediciones[0];
    if (unaSola && pertenencia && edicion) {
      void pertenencia(edicion)
        .then((ids) => {
          inicial = new Set(ids);
          marcadas = new Set(ids);
        })
        .catch(() => undefined);
    }
  });

  function alternar(id: string) {
    const siguiente = new Set(marcadas);
    if (siguiente.has(id)) siguiente.delete(id);
    else siguiente.add(id);
    marcadas = siguiente;
  }

  async function crear() {
    const nombre = nombreNueva.trim();
    if (!nombre || ocupado) return;
    ocupado = true;
    try {
      const nueva = await alCrear(nombre);
      if (nueva) marcadas = new Set([...marcadas, nueva.id]);
      nombreNueva = '';
    } finally {
      ocupado = false;
    }
  }

  const anadir = $derived([...marcadas].filter((id) => !inicial.has(id)));
  const quitar = $derived(unaSola ? [...inicial].filter((id) => !marcadas.has(id)) : []);

  async function aplicar() {
    if (ocupado) return;
    ocupado = true;
    try {
      await alAplicar(anadir, quitar);
      cerrar();
    } finally {
      ocupado = false;
    }
  }
</script>

<Dialogo
  titulo={ediciones.length > 1
    ? texto('anadirAColeccionVarias').replace('{n}', String(ediciones.length))
    : texto('anadirAColeccion')}
  {abierto}
  {cerrar}
  etiquetaCerrar={texto('cerrar')}
>
  <div class="nb-dc">
    {#if colecciones.length === 0}
      <p class="nb-dc-vacio">{texto('sinColeccionesAun')}</p>
    {:else}
      <ul class="nb-dc-lista" aria-label={texto('colecciones')}>
        {#each colecciones as coleccion (coleccion.id)}
          <li>
            <label class="nb-dc-fila">
              <input
                type="checkbox"
                checked={marcadas.has(coleccion.id)}
                onchange={() => alternar(coleccion.id)}
              />
              <span class="nb-dc-nombre">{coleccion.name}</span>
              <span class="nb-dc-cuenta">{coleccion.members}</span>
            </label>
          </li>
        {/each}
      </ul>
    {/if}

    <form
      class="nb-dc-nueva"
      onsubmit={(e) => {
        e.preventDefault();
        void crear();
      }}
    >
      <input
        type="text"
        placeholder={texto('nombreColeccion')}
        aria-label={texto('nuevaColeccion')}
        maxlength="120"
        bind:value={nombreNueva}
      />
      <Button variante="contorno" tipo="submit" deshabilitado={!nombreNueva.trim() || ocupado}>
        <Icon nombre="mas" tamano={15} />
        {texto('nuevaColeccion')}
      </Button>
    </form>

    <div class="nb-dc-acciones">
      <Button variante="contorno" onclick={cerrar}>{texto('cancelar')}</Button>
      <Button
        variante="primario"
        deshabilitado={ocupado || (anadir.length === 0 && quitar.length === 0)}
        onclick={() => void aplicar()}
      >
        {texto('guardarColecciones')}
      </Button>
    </div>
  </div>
</Dialogo>

<style>
  .nb-dc {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-4);
  }

  .nb-dc-lista {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-1);
    max-height: 18rem;
    margin: 0;
    padding: 0;
    overflow-y: auto;
    list-style: none;
  }

  .nb-dc-fila {
    display: flex;
    align-items: center;
    gap: var(--nb-space-3);
    min-height: 2.5rem;
    padding: var(--nb-space-2) var(--nb-space-3);
    border-radius: var(--nb-radius-md);
    background: var(--m3c-surface-container);
    cursor: pointer;
  }

  .nb-dc-fila:hover {
    background: var(--m3c-surface-container-highest);
  }

  .nb-dc-fila input {
    width: 1.125rem;
    height: 1.125rem;
    accent-color: var(--m3c-primary);
  }

  .nb-dc-nombre {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .nb-dc-cuenta {
    color: var(--m3c-on-surface-variant);
    font-size: var(--nb-text-xs);
    font-variant-numeric: tabular-nums;
  }

  .nb-dc-vacio {
    margin: 0;
    color: var(--m3c-on-surface-variant);
  }

  .nb-dc-nueva {
    display: flex;
    gap: var(--nb-space-2);
  }

  .nb-dc-nueva input {
    flex: 1;
    min-width: 0;
    min-height: 2.375rem;
    padding: 0 var(--nb-space-3);
    border: var(--nb-borde-control, 1px solid var(--m3c-outline-variant));
    border-radius: var(--nb-radio-control);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface);
    font: inherit;
  }

  .nb-dc-acciones {
    display: flex;
    justify-content: flex-end;
    gap: var(--nb-space-2);
  }
</style>
