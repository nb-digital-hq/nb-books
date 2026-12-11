<script lang="ts">
  import type { Snippet } from 'svelte';
  import Icon from './Icon.svelte';
  import IconButton from './IconButton.svelte';

  let {
    titulo,
    abierto,
    cerrar,
    etiquetaCerrar,
    children
  }: {
    titulo: string;
    abierto: boolean;
    cerrar: () => void;
    etiquetaCerrar: string;
    children: Snippet;
  } = $props();
  let dialogo: HTMLDialogElement | undefined = $state();
  $effect(() => {
    if (abierto && dialogo && !dialogo.open) dialogo.showModal();
    else if (!abierto && dialogo?.open) dialogo.close();
  });
</script>

<dialog bind:this={dialogo} class="nb-dialogo" aria-label={titulo} onclose={cerrar}>
  <header class="nb-dialogo-cabecera">
    <h2>{titulo}</h2>
    <IconButton etiqueta={etiquetaCerrar} onclick={cerrar}><Icon nombre="cerrar" /></IconButton>
  </header>
  <div class="nb-dialogo-contenido">{@render children()}</div>
</dialog>

<style>
  .nb-dialogo {
    width: min(44rem, calc(100vw - var(--nb-space-6)));
    max-height: calc(100dvh - var(--nb-space-6));
    padding: var(--nb-space-5);
    border: var(--nb-borde-flotante);
    border-radius: var(--nb-radio-dialogo);
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface);
    box-shadow: var(--nb-sombra-dialogo);
  }
  .nb-dialogo::backdrop {
    background: color-mix(in srgb, var(--m3c-scrim) 50%, transparent);
  }
  .nb-dialogo-cabecera {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--nb-space-4);
    margin-bottom: var(--nb-space-4);
  }
  .nb-dialogo-cabecera h2 {
    margin: 0;
    font-size: var(--nb-text-lg);
  }
  .nb-dialogo-contenido {
    min-width: 0;
  }
</style>
