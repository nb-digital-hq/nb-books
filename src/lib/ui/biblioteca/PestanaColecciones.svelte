<!--
  @component
  Pestaña de Colecciones dentro de la Biblioteca (estilo NB Sound).
-->
<script lang="ts">
  import { idioma, textos } from '$lib/i18n';
  import { TEXTOS_DE_PANELES } from '$lib/i18n/locales/paneles';
  import type { CollectionSummary } from '$lib/bindings';

  import Button from '../Button.svelte';
  import Icon from '../Icon.svelte';
  import IconButton from '../IconButton.svelte';
  import EmptyState from '../vistas/EmptyState.svelte';

  interface Props {
    colecciones: readonly CollectionSummary[];
    activa?: string | null;
    alElegir: (coleccion: CollectionSummary) => void;
    alCrear: (nombre: string) => Promise<void> | void;
    /** Abre «+ Añadir obras» para una colección. */
    alAnadirObras?: (coleccion: CollectionSummary) => void;
    alRenombrar: (id: string, nombre: string) => Promise<void> | void;
    alBorrar: (id: string) => Promise<void> | void;
  }

  let {
    colecciones,
    activa = null,
    alElegir,
    alCrear,
    alAnadirObras,
    alRenombrar,
    alBorrar
  }: Props = $props();

  const t = $derived(TEXTOS_DE_PANELES[idioma()].colecciones);
  const tb = $derived(textos().biblioteca);
  const cifra = $derived(new Intl.NumberFormat(idioma()));

  let creando = $state(false);
  let nuevoNombre = $state('');
  let renombrandoId = $state<string | null>(null);
  let nombreEditado = $state('');
  let confirmandoBorrarId = $state<string | null>(null);
  let errorNombre = $state<string | null>(null);

  function etiquetaObras(n: number): string {
    return n === 1 ? tb.unaObra : tb.variasObras.replace('{n}', cifra.format(n));
  }

  async function enviarCreacion(e: SubmitEvent) {
    e.preventDefault();
    const limpio = nuevoNombre.trim();
    if (!limpio) {
      errorNombre = t.sinNombre;
      return;
    }
    if (colecciones.some((c) => c.name.trim().toLowerCase() === limpio.toLowerCase())) {
      errorNombre = t.repetido;
      return;
    }
    errorNombre = null;
    await alCrear(limpio);
    nuevoNombre = '';
    creando = false;
  }

  async function enviarRenombrado(id: string) {
    const limpio = nombreEditado.trim();
    if (!limpio) return;
    await alRenombrar(id, limpio);
    renombrandoId = null;
    nombreEditado = '';
  }
</script>

<div class="nb-colecciones-tab">
  <div class="nb-colecciones-cabecera">
    {#if creando}
      <form class="nb-form-nueva" onsubmit={enviarCreacion}>
        <input
          type="text"
          class="nb-entrada"
          placeholder={t.nombre}
          aria-label={t.nombre}
          bind:value={nuevoNombre}
        />
        <Button variante="primario" tipo="submit">{t.crear}</Button>
        <Button
          variante="contorno"
          onclick={() => {
            creando = false;
            errorNombre = null;
          }}
        >
          {t.cancelar}
        </Button>
      </form>
      {#if errorNombre}
        <p class="nb-error-linea" role="alert">{errorNombre}</p>
      {/if}
    {:else}
      <Button variante="primario" onclick={() => (creando = true)}>
        <Icon nombre="mas" tamano={16} />
        {t.nueva}
      </Button>
    {/if}
  </div>

  {#if colecciones.length === 0}
    <EmptyState icono="carpeta" mensaje={t.vacio} />
  {:else}
    <ul class="nb-rejilla-colecciones">
      {#each colecciones as col (col.id)}
        <li class="nb-tarjeta-col" data-activa={activa === col.id}>
          {#if renombrandoId === col.id}
            <div class="nb-col-editar">
              <input
                type="text"
                class="nb-entrada"
                aria-label={t.nombre}
                bind:value={nombreEditado}
                onkeydown={(e) => {
                  if (e.key === 'Enter') void enviarRenombrado(col.id);
                  if (e.key === 'Escape') renombrandoId = null;
                }}
              />
              <div class="nb-col-acciones-ed">
                <Button variante="primario" onclick={() => void enviarRenombrado(col.id)}>
                  {t.guardar}
                </Button>
                <Button variante="contorno" onclick={() => (renombrandoId = null)}>
                  {t.cancelar}
                </Button>
              </div>
            </div>
          {:else if confirmandoBorrarId === col.id}
            <div class="nb-col-confirmar">
              <p class="nb-col-pregunta">{t.borrarPregunta}</p>
              <div class="nb-col-acciones-ed">
                <Button
                  variante="peligro"
                  onclick={async () => {
                    await alBorrar(col.id);
                    confirmandoBorrarId = null;
                  }}
                >
                  {t.borrar}
                </Button>
                <Button variante="contorno" onclick={() => (confirmandoBorrarId = null)}>
                  {t.cancelar}
                </Button>
              </div>
            </div>
          {:else}
            <button type="button" class="nb-col-abrir" onclick={() => alElegir(col)}>
              <span class="nb-col-icono"><Icon nombre="carpeta" tamano={24} /></span>
              <span class="nb-col-meta">
                <span class="nb-col-nombre">{col.name}</span>
                <span class="nb-col-cuenta">{etiquetaObras(col.members)}</span>
              </span>
            </button>
            <div class="nb-col-botones">
              {#if alAnadirObras}
                <IconButton etiqueta={t.anadirObras} onclick={() => alAnadirObras(col)}>
                  <Icon nombre="mas" tamano={16} />
                </IconButton>
              {/if}
              <IconButton
                etiqueta={t.renombrar}
                onclick={() => {
                  renombrandoId = col.id;
                  nombreEditado = col.name;
                }}
              >
                <Icon nombre="editar" tamano={16} />
              </IconButton>
              <IconButton etiqueta={t.borrar} onclick={() => (confirmandoBorrarId = col.id)}>
                <Icon nombre="borrar" tamano={16} />
              </IconButton>
            </div>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .nb-colecciones-tab {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-4);
  }

  .nb-colecciones-cabecera {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--nb-space-2);
  }

  .nb-form-nueva {
    display: flex;
    align-items: center;
    gap: var(--nb-space-2);
    flex-wrap: wrap;
  }

  .nb-entrada {
    padding: var(--nb-space-2) var(--nb-space-3);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--nb-radius-md);
    background: var(--m3c-surface);
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--nb-text-sm);
  }

  .nb-error-linea {
    margin: 0;
    color: var(--nb-danger);
    font-size: var(--nb-text-sm);
  }

  .nb-rejilla-colecciones {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(16rem, 1fr));
    gap: var(--nb-space-3);
  }

  .nb-tarjeta-col {
    display: flex;
    align-items: center;
    gap: var(--nb-space-2);
    padding: var(--nb-space-3);
    border-radius: var(--nb-radio-tarjeta);
    border: var(--nb-borde-tarjeta);
    background: var(--m3c-surface-container-high);
    box-shadow: var(--nb-sombra-tarjeta);
  }

  .nb-tarjeta-col[data-activa='true'] {
    border-color: var(--m3c-primary);
    background: var(--m3c-secondary-container);
  }

  .nb-col-abrir {
    flex: 1 1 auto;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: var(--nb-space-3);
    padding: var(--nb-space-1);
    border: none;
    background: transparent;
    color: inherit;
    text-align: left;
    cursor: pointer;
    font: inherit;
  }

  .nb-col-icono {
    display: grid;
    place-items: center;
    width: 2.5rem;
    height: 2.5rem;
    border-radius: var(--nb-radius-md);
    background: var(--m3c-surface-container-high);
    color: var(--m3c-primary);
    flex-shrink: 0;
  }

  .nb-col-meta {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .nb-col-nombre {
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .nb-col-cuenta {
    font-size: var(--nb-text-xs);
    color: var(--m3c-on-surface-variant);
  }

  .nb-col-botones {
    display: flex;
    align-items: center;
    gap: var(--nb-space-1);
    flex-shrink: 0;
  }

  .nb-col-editar,
  .nb-col-confirmar {
    width: 100%;
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-2);
    padding: var(--nb-space-2);
  }

  .nb-col-pregunta {
    margin: 0;
    font-size: var(--nb-text-xs);
    color: var(--m3c-on-surface-variant);
  }

  .nb-col-acciones-ed {
    display: flex;
    gap: var(--nb-space-2);
    flex-wrap: wrap;
  }
</style>
