<!--
  @component
  El marco de una sesión de repaso o de una tanda de retos: por dónde se va, cómo
  se sale, y una columna de lectura en medio sin nada más.
-->
<script lang="ts">
  import type { Snippet } from 'svelte';

  import Icon from '../Icon.svelte';
  import IconButton from '../IconButton.svelte';

  interface Props {
    titulo: string;
    salir: string;
    alSalir: () => void;
    hechas: number;
    total: number;
    /** «3 de 12», o vacío si no procede. */
    cuenta: string;
    children: Snippet;
  }

  let { titulo, salir, alSalir, hechas, total, cuenta, children }: Props = $props();
</script>

<section class="nb-practica" aria-label={titulo}>
  <header class="nb-practica-cabecera">
    <IconButton etiqueta={salir} onclick={alSalir}><Icon nombre="cerrar" /></IconButton>
    <div
      class="nb-practica-carril"
      role="progressbar"
      aria-label={titulo}
      aria-valuemin={0}
      aria-valuemax={Math.max(1, total)}
      aria-valuenow={hechas}
    >
      <span style:width="{(hechas / Math.max(1, total)) * 100}%"></span>
    </div>
    <span class="nb-practica-cuenta">{cuenta}</span>
  </header>
  <div class="nb-practica-columna">{@render children()}</div>
</section>

<style>
  .nb-practica {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-4);
    box-sizing: border-box;
    min-height: 100%;
    padding: var(--nb-space-3) var(--nb-space-4) var(--nb-space-5);
  }

  .nb-practica-cabecera {
    display: flex;
    align-items: center;
    gap: var(--nb-space-4);
  }

  .nb-practica-carril {
    flex: 1;
    height: 6px;
    overflow: hidden;
    border-radius: var(--nb-radius-full);
    background: color-mix(in srgb, var(--m3c-on-surface) 12%, transparent);
  }

  .nb-practica-carril > span {
    display: block;
    height: 100%;
    background: var(--m3c-primary);
    transition: width var(--nb-motion-base) var(--nb-easing);
  }

  .nb-practica-cuenta {
    min-width: 4rem;
    text-align: right;
    font-size: var(--nb-text-sm);
    font-variant-numeric: tabular-nums;
    color: var(--m3c-on-surface-variant);
  }

  .nb-practica-columna {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--nb-space-5);
    width: min(100%, 42rem);
    margin: 0 auto;
  }
</style>
