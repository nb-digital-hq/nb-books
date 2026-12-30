<!--
  @component
  Las opciones de una pregunta. Al elegir una se resuelve: la correcta queda
  marcada con su icono y no solo con el color.
-->
<script lang="ts">
  import Icon from '../Icon.svelte';

  interface Props {
    opciones: readonly string[];
    etiqueta: string;
    elegida: number | null;
    /** La correcta, cuando ya se puede decir. */
    correcta: number | null;
    alElegir: (i: number) => void;
  }

  let { opciones, etiqueta, elegida, correcta, alElegir }: Props = $props();
</script>

<ol class="nb-opciones" aria-label={etiqueta}>
  {#each opciones as opcion, i (i)}
    <li>
      <button
        type="button"
        class="nb-opcion"
        data-estado={correcta === null
          ? undefined
          : i === correcta
            ? 'correcta'
            : i === elegida
              ? 'fallada'
              : 'otra'}
        aria-pressed={elegida === i}
        disabled={correcta !== null}
        onclick={() => alElegir(i)}
      >
        <span class="nb-opcion-numero" aria-hidden="true">
          {#if correcta !== null && i === correcta}
            <Icon nombre="comprobado" tamano={16} />
          {:else if correcta !== null && i === elegida}
            <Icon nombre="cerrar" tamano={16} />
          {:else}{i + 1}{/if}
        </span>
        <span>{opcion}</span>
      </button>
    </li>
  {/each}
</ol>

<style>
  .nb-opciones {
    display: grid;
    gap: var(--nb-space-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .nb-opcion {
    display: grid;
    grid-template-columns: 1.75rem minmax(0, 1fr);
    align-items: center;
    gap: var(--nb-space-3);
    width: 100%;
    min-height: 3.25rem;
    padding: var(--nb-space-3) var(--nb-space-4);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container-low);
    color: var(--m3c-on-surface);
    font: inherit;
    line-height: 1.45;
    text-align: left;
    overflow-wrap: anywhere;
    cursor: pointer;
    transition: background var(--nb-motion-fast) var(--nb-easing);
  }

  .nb-opcion:hover:not(:disabled) {
    background: var(--m3c-surface-container-high);
  }

  .nb-opcion:disabled {
    cursor: default;
  }

  .nb-opcion-numero {
    display: grid;
    place-items: center;
    width: 1.75rem;
    height: 1.75rem;
    border-radius: var(--nb-radius-full);
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-on-surface-variant);
    font-size: var(--nb-text-xs);
    font-weight: 600;
  }

  .nb-opcion[data-estado='correcta'] {
    border-color: var(--m3c-primary);
    background: var(--m3c-primary-container);
    color: var(--m3c-on-primary-container);
  }

  .nb-opcion[data-estado='correcta'] .nb-opcion-numero {
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }

  .nb-opcion[data-estado='fallada'] {
    border-color: var(--m3c-outline);
  }

  .nb-opcion[data-estado='otra'] {
    color: var(--m3c-on-surface-variant);
  }
</style>
