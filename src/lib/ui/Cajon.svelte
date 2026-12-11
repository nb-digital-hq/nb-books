<!--
  @component
  Cajón lateral acoplado a la derecha (estilo NB Sound):
  para Importar, Dispositivos y Audiolibros desde la barra superior.
-->
<script lang="ts">
  import { onMount, type Snippet } from 'svelte';

  import { textos } from '$lib/i18n';

  import Icon from './Icon.svelte';
  import type { NombreDeIcono } from './iconos';

  interface Props {
    titulo: string;
    subtitulo?: string;
    icono: NombreDeIcono;
    alCerrar: () => void;
    children: Snippet;
  }

  let { titulo, subtitulo, icono, alCerrar, children }: Props = $props();

  let dialogo: HTMLDialogElement | undefined = $state();
  onMount(() => {
    const anterior = document.activeElement;
    dialogo?.showModal();
    return () => {
      dialogo?.close();
      if (anterior instanceof HTMLElement && anterior.isConnected) anterior.focus();
    };
  });
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
<dialog
  class="nb-cajon"
  bind:this={dialogo}
  aria-label={titulo}
  oncancel={(evento) => {
    evento.preventDefault();
    alCerrar();
  }}
  onclick={(evento) => {
    if (evento.target === dialogo) alCerrar();
  }}
>
  <aside class="nb-cajon-panel" aria-label={titulo}>
    <header class="nb-cajon-cabecera">
      <div class="nb-cajon-titulos">
        <h2><Icon nombre={icono} tamano={22} /><span>{titulo}</span></h2>
        {#if subtitulo}<p class="nb-cajon-sub">{subtitulo}</p>{/if}
      </div>
      <button
        type="button"
        class="nb-cajon-cerrar"
        onclick={alCerrar}
        aria-label={textos().carcasa.cerrarPanel}
        title={textos().carcasa.cerrarPanel}
      >
        <Icon nombre="cerrar" tamano={20} />
      </button>
    </header>
    <div class="nb-cajon-cuerpo">
      {@render children()}
    </div>
  </aside>
</dialog>

<style>
  .nb-cajon {
    position: fixed;
    inset: 0;
    width: 100%;
    max-width: none;
    height: 100%;
    max-height: none;
    margin: 0;
    padding: 0;
    border: none;
    background: transparent;
    color: var(--m3c-on-surface);
  }

  .nb-cajon::backdrop {
    background: var(--m3c-scrim);
    opacity: 0.45;
  }

  .nb-cajon-panel {
    position: fixed;
    top: 0;
    right: 0;
    bottom: 0;
    z-index: 30;
    display: flex;
    flex-direction: column;
    width: min(92vw, 30rem);
    max-width: 100%;
    border-left: 1px solid var(--m3c-outline-variant);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface);
    box-shadow: var(--m3-elevation-3);
  }

  .nb-cajon-cabecera {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--nb-space-3);
    padding: var(--nb-space-5);
    border-bottom: 1px solid var(--m3c-outline-variant);
    background: var(--m3c-surface-container-high);
  }

  .nb-cajon-titulos {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-1);
    min-width: 0;
  }

  .nb-cajon-cabecera h2 {
    display: flex;
    align-items: center;
    gap: var(--nb-space-2);
    margin: 0;
    font-family: var(--nb-font-ui);
    font-size: var(--nb-text-lg);
    font-weight: 700;
    color: var(--m3c-on-surface);
  }

  .nb-cajon-sub {
    margin: 0;
    font-size: var(--nb-text-xs);
    color: var(--m3c-on-surface-variant);
    line-height: 1.35;
  }

  .nb-cajon-cerrar {
    display: grid;
    place-items: center;
    flex-shrink: 0;
    width: 2.25rem;
    height: 2.25rem;
    padding: 0;
    border: none;
    border-radius: var(--nb-radius-full);
    background: transparent;
    color: var(--m3c-on-surface);
    cursor: pointer;
    transition:
      background var(--nb-motion-fast) var(--nb-easing),
      border-color var(--nb-motion-fast) var(--nb-easing),
      color var(--nb-motion-fast) var(--nb-easing);
  }

  .nb-cajon-cerrar:hover {
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface);
  }

  .nb-cajon-cuerpo {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-4);
    flex: 1 1 auto;
    min-height: 0;
    overflow-y: auto;
    padding: var(--nb-space-5);
    overscroll-behavior: contain;
  }

  .nb-cajon-cabecera h2 :global(svg) {
    color: var(--m3c-primary);
  }
</style>
