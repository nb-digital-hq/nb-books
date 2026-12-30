<!--
  @component
  Selector desplegable unificado de escritorio en capa superior nativa (`popover="auto"`),
  con volteo vertical y ajuste automático contra los límites del viewport.
-->
<script module lang="ts">
  import type { NombreDeIcono } from './iconos';

  export interface OpcionDeMenu<V extends string | number = string> {
    valor: V;
    etiqueta: string;
    icono?: NombreDeIcono;
  }
</script>

<script lang="ts" generics="T extends string | number">
  import Icon from './Icon.svelte';
  import { popup } from './popup';

  interface Props {
    opciones: readonly OpcionDeMenu<T>[];
    valor: T;
    onchange?: (nuevoValor: T) => void;
    rotulo?: string;
    prefijo?: string;
    ariaLabel?: string;
    deshabilitado?: boolean;
    icono?: NombreDeIcono;
    compacto?: boolean;
    anchoCompleto?: boolean;
    alineacion?: 'izquierda' | 'derecha';
    id?: string;
  }

  let {
    opciones,
    valor = $bindable(),
    onchange,
    rotulo,
    prefijo,
    ariaLabel,
    deshabilitado = false,
    icono,
    compacto = false,
    anchoCompleto = false,
    alineacion = 'izquierda',
    id
  }: Props = $props();

  let abierto = $state(false);
  let botonRef = $state<HTMLButtonElement | null>(null);
  let popoverRef = $state<HTMLDivElement | null>(null);

  const opcionSeleccionada = $derived(opciones.find((o) => o.valor === valor) ?? opciones[0]);

  function alternar() {
    if (deshabilitado || !popoverRef || !botonRef) return;
    if (typeof popoverRef.showPopover === 'function') {
      if (abierto) popoverRef.hidePopover();
      else popoverRef.showPopover();
    } else {
      abierto = !abierto;
    }
  }

  function seleccionar(op: OpcionDeMenu<T>) {
    valor = op.valor;
    onchange?.(op.valor);
    if (popoverRef && typeof popoverRef.hidePopover === 'function') {
      try {
        popoverRef.hidePopover();
      } catch {
        abierto = false;
      }
    } else {
      abierto = false;
    }
    botonRef?.focus();
  }

  function alPulsarTecla(e: KeyboardEvent) {
    if (['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(e.key)) {
      e.preventDefault();
      if (!abierto) alternar();
    }
  }
</script>

<div class="nb-menu-selector" class:nb-menu-compacto={compacto} class:nb-menu-ancho={anchoCompleto}>
  {#if rotulo}
    <span class="nb-menu-rotulo">{rotulo}</span>
  {/if}
  <button
    {id}
    type="button"
    class="nb-menu-gatillo"
    bind:this={botonRef}
    onclick={alternar}
    onkeydown={alPulsarTecla}
    disabled={deshabilitado}
    aria-haspopup="listbox"
    aria-expanded={abierto}
    aria-label={ariaLabel ?? rotulo}
  >
    {#if opcionSeleccionada?.icono ?? icono}
      <Icon nombre={(opcionSeleccionada?.icono ?? icono)!} tamano={16} />
    {/if}
    {#if prefijo}
      <span class="nb-menu-prefijo">{prefijo}</span>
    {/if}
    <span class="nb-menu-texto">{opcionSeleccionada?.etiqueta ?? ''}</span>
    <span class="nb-menu-flecha" aria-hidden="true">
      <Icon nombre="abajo" tamano={14} />
    </span>
  </button>

  <div
    class="nb-menu-popover"
    popover="auto"
    use:popup={{ ancla: () => botonRef, alineacion: () => alineacion }}
    bind:this={popoverRef}
    ontoggle={(e) => (abierto = e.newState === 'open')}
  >
    {#if abierto}
      <div class="nb-menu-opciones" role="listbox" tabindex="-1">
        {#each opciones as op (op.valor)}
          {@const esActivo = op.valor === valor}
          <button
            type="button"
            class="nb-menu-opcion"
            class:nb-menu-activa={esActivo}
            role="option"
            aria-selected={esActivo}
            onclick={() => seleccionar(op)}
          >
            {#if op.icono}
              <Icon nombre={op.icono} tamano={16} />
            {/if}
            <span class="nb-menu-etiqueta">{op.etiqueta}</span>
            {#if esActivo}
              <span class="nb-menu-check">
                <Icon nombre="comprobado" tamano={14} />
              </span>
            {/if}
          </button>
        {/each}
      </div>
    {/if}
  </div>
</div>

<style>
  .nb-menu-selector {
    position: relative;
    display: inline-flex;
    align-items: center;
    gap: var(--nb-space-2);
    max-width: 100%;
  }

  .nb-menu-selector.nb-menu-ancho {
    display: flex;
    width: 100%;
  }

  .nb-menu-rotulo {
    color: var(--m3c-on-surface-variant);
    font-size: var(--nb-text-xs);
    font-weight: 500;
  }

  .nb-menu-gatillo {
    display: inline-flex;
    align-items: center;
    gap: var(--nb-space-2);
    min-width: 0;
    min-height: 2.375rem;
    padding: 0 var(--nb-space-4);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--nb-radio-select);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--nb-text-sm);
    font-weight: 500;
    cursor: pointer;
    transition:
      background var(--nb-motion-fast) var(--nb-easing),
      border-color var(--nb-motion-fast) var(--nb-easing);
  }

  .nb-menu-ancho .nb-menu-gatillo {
    width: 100%;
    justify-content: space-between;
  }

  /* Con poco espacio cede primero el rótulo: el valor elegido es lo que hay que leer. */
  .nb-menu-prefijo {
    min-width: 0;
    flex-shrink: 1000;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--m3c-on-surface-variant);
  }

  .nb-menu-flecha {
    display: inline-flex;
    align-items: center;
    margin-inline-start: auto;
    color: var(--m3c-on-surface-variant);
  }

  .nb-menu-gatillo:hover:not(:disabled) {
    background: var(--m3c-surface-container-high);
    border-color: var(--m3c-outline);
  }

  .nb-menu-gatillo[aria-expanded='true'] {
    border-color: var(--m3c-primary);
  }

  .nb-menu-gatillo:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .nb-menu-texto {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .nb-menu-popover {
    position: fixed;
    inset: auto;
    margin: 0;
    padding: 0;
    border: none;
    background: transparent;
    overflow: visible;
  }

  .nb-menu-popover:popover-open {
    display: block;
  }

  .nb-menu-opciones {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 11rem;
    max-height: 20rem;
    overflow-x: hidden;
    overflow-y: auto;
    padding: var(--nb-space-2);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--nb-radius-md);
    background: var(--m3c-surface-container-high);
    box-shadow: var(--m3-elevation-2);
  }

  .nb-menu-opcion {
    position: relative;
    display: flex;
    align-items: center;
    gap: var(--nb-space-2);
    width: 100%;
    min-height: 2.125rem;
    padding: var(--nb-space-1) var(--nb-space-3);
    flex-shrink: 0;
    overflow: hidden;
    border: none;
    border-radius: var(--nb-radio-control);
    background: transparent;
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--nb-text-sm);
    text-align: left;
    cursor: pointer;
    transition: background var(--nb-motion-fast) var(--nb-easing);
  }

  /* El foco se dibuja dentro de la cápsula: ni el anillo ni el hover invaden el
     redondeado de la opción ni el borde del menú. */
  .nb-menu-opcion:focus-visible {
    border-radius: var(--nb-radio-control);
    outline-offset: -2px;
  }

  .nb-menu-opcion:hover {
    background: var(--m3c-surface-container-highest);
  }

  .nb-menu-opcion.nb-menu-activa {
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
    font-weight: 600;
  }

  .nb-menu-opcion.nb-menu-activa:hover {
    background: color-mix(
      in srgb,
      var(--m3c-on-secondary-container) 8%,
      var(--m3c-secondary-container)
    );
  }

  .nb-menu-etiqueta {
    flex: 1;
    white-space: nowrap;
  }

  .nb-menu-check {
    display: inline-flex;
    align-items: center;
    color: var(--m3c-primary);
  }

  .nb-menu-compacto .nb-menu-gatillo {
    min-height: 1.875rem;
    padding: 0 var(--nb-space-3);
    font-size: var(--nb-text-xs);
  }
</style>
